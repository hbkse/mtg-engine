//! Firebending (rule 702.189) and the mana pool emptying it and other
//! effects change (rule 106.4).
//!
//! Firebending N is a triggered ability: attacking, it adds N {R} kept
//! until end of combat (`Effect::UntilEndOfCombat` over mana kept until end
//! of turn, `ManaUnit::until_end_of_combat`), then records that its
//! controller firebent (702.189b, `Effect::Bent`).
//!
//! Rule 106.4: each player's pool empties as each step and phase ends
//! (`empty_mana_pools`, called as a step ends), except mana an effect keeps
//! (`ManaUnit::persistent`, "you don't lose unspent [type] mana",
//! `StaticAbility::KeepUnspentMana`); a replacement effect may change mana
//! that would be lost instead ("that mana becomes red instead",
//! `ProposedEvent::LoseUnspentMana` with `Instead::BecomeMana`).

use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use crate::effect::{Amount, Effect, ManaProduce};
use crate::engine::replacement::{self, Applicable};
use crate::event::Bending;
use crate::i18n::msg;
use crate::mana::ManaType;
use crate::state::GameState;

impl Ability {
    /// Firebending N (rule 702.189a): "Whenever this creature attacks, add
    /// N {R}. Until end of combat, you don't lose this mana as steps and
    /// phases end."
    pub fn firebending(n: u32) -> Ability {
        Ability::firebending_ability(
            ManaProduce::Fixed(vec![ManaType::Red; n as usize]),
            &format!(
                "Firebending {n} (Whenever this creature attacks, add {}. This mana lasts until end of combat.)",
                "{R}".repeat(n as usize)
            ),
        )
    }

    /// "Firebending X, where X is [amount]" (rule 702.189a, X computed as
    /// it resolves).
    pub fn firebending_x(x: Amount) -> Ability {
        Ability::firebending_ability(
            ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: x,
            },
            "Firebending X (Whenever this creature attacks, add X {R}. This mana lasts until end of combat.)",
        )
    }

    fn firebending_ability(mana: ManaProduce, text: &str) -> Ability {
        Self::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::UntilEndOfCombat(Box::new(Effect::ProduceMana {
                    mana,
                    restriction: None,
                    rider: None,
                    persistent: true,
                })),
                // Rule 702.189b: its controller firebent as it resolved.
                Effect::Bent(Bending::Fire),
            ]),
        )
        .with_text(text)
    }
}

/// Rule 106.4: each player's mana pool empties as a step or phase ends:
/// the player loses the unspent mana nothing keeps. "You don't lose unspent
/// [type] mana" keeps it; "if you would lose unspent mana, it becomes [type]
/// instead" replaces its loss (614.1a).
pub(crate) fn empty_mana_pools(s: &mut GameState) {
    for p in s.apnap_order() {
        lose_unspent_mana(s, p, true);
    }
}

/// Rule 106.4: player `p` loses their unspent mana: as a step or phase ends
/// (`as_steps_end`: only what nothing keeps), or all of it by an effect
/// ("that player loses all unspent mana"). Either way "if you would lose
/// unspent mana, it becomes [type] instead" replaces the loss (614.1a).
/// The mana actually lost.
pub(crate) fn lose_unspent_mana(
    s: &mut GameState,
    p: crate::ids::PlayerId,
    as_steps_end: bool,
) -> Vec<crate::mana::ManaUnit> {
    {
        if s.player(p).mana_pool.is_empty() {
            return vec![];
        }
        // "You / players don't lose unspent mana [as steps and phases
        // end]", from any player's permanent that names this one.
        let kept: Vec<Option<ManaType>> = if !as_steps_end {
            vec![]
        } else {
            let s: &GameState = s;
            let _layers = s.layer_session();
            s.static_sources()
                .flat_map(|src| {
                    s.active_statics(src)
                        .into_iter()
                        .filter_map(move |st| match st {
                            StaticAbility::KeepUnspentMana { mana, who }
                                if GameState::who_ok(who, p, src.controller) =>
                            {
                                Some(mana)
                            }
                            _ => None,
                        })
                })
                .collect()
        };
        let keeps = |u: &crate::mana::ManaUnit| {
            as_steps_end && (u.persistent || kept.iter().any(|k| k.is_none_or(|k| k == u.kind)))
        };
        let losing = s.player(p).mana_pool.units.iter().any(|u| !keeps(u));
        if !losing {
            return vec![];
        }
        let mut becomes: Option<ManaType> = None;
        replacement::apply_all(
            s,
            &mut becomes,
            p,
            crate::target::Target::Player(p),
            |s, _| {
                msg!(
                    "replacement-event-lose-unspent-mana",
                    player = s.player_arg(p)
                )
            },
            |s, becomes| {
                if becomes.is_some() {
                    return vec![];
                }
                replacement::static_effects(s, None)
                    .into_iter()
                    .filter_map(|(src, index, st)| match st {
                        StaticAbility::Replace {
                            event: ProposedEvent::LoseUnspentMana { who },
                            instead: Instead::BecomeMana(kind),
                        } if GameState::who_ok(who, p, src.controller) => {
                            Some(Applicable::of_static(src, index, kind))
                        }
                        _ => None,
                    })
                    .collect()
            },
            |_, becomes, kind| *becomes = Some(kind),
        );
        let pool = &mut s.player_mut(p).mana_pool;
        match becomes {
            Some(kind) => {
                // It's the same mana, of another type: what it may be spent
                // on and what spending it does (106.6) stay with it.
                for u in pool.units.iter_mut() {
                    if !keeps(u) {
                        u.kind = kind;
                        u.persistent = false;
                        u.until_end_of_combat = false;
                    }
                }
                s.log(msg!(
                    "log-unspent-mana-becomes",
                    player = s.player_arg(p),
                    mana = crate::engine::log::mana_type(kind)
                ));
                vec![]
            }
            None => {
                let (kept, lost): (Vec<_>, Vec<_>) = std::mem::take(&mut pool.units)
                    .into_iter()
                    .partition(|u| keeps(u));
                pool.units = kept;
                // "A player losing unspent mana causes that player to lose
                // that much life": at the same time, and once however many
                // effects say so.
                if !lost.is_empty()
                    && let Some(cause) = costs_life(s, p)
                {
                    crate::engine::damage::lose_life(s, p, lost.len() as i32, cause);
                }
                lost
            }
        }
    }
}

/// The controller of what has `p` lose life for the unspent mana they lose
/// (`StaticAbility::UnspentManaCostsLife`), if anything does.
fn costs_life(s: &GameState, p: crate::ids::PlayerId) -> Option<crate::ids::PlayerId> {
    let _layers = s.layer_session();
    s.static_sources()
        .find(|src| {
            s.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::UnspentManaCostsLife { who }
                if GameState::who_ok(*who, p, src.controller))
            })
        })
        .map(|src| src.controller)
}
