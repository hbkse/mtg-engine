//! Equip (rule 702.6): "Equip [cost]" means "[Cost]: Attach this permanent
//! to target creature you control. Activate only as a sorcery." The keyword
//! stays an `Ability` variant (`Equip`, `EquipQuality`, `EquipCostsLess`,
//! `EquipWith`) so the card knows it's Equipment-like; its activated form
//! comes from [`activated_form`] (extension point
//! `mechanics::activated_form`).
//!
//! - A cost that isn't only mana ("Equip—Sacrifice another nonland
//!   permanent", "Equip—{2}, Pay 2 life", 702.6a) is `Ability::EquipWith`,
//!   built by [`Ability::equip_with`].
//! - Rule 118.9: "You may pay [cost] rather than pay the equip cost of the
//!   first equip ability you activate each turn" (or power-up, or cycling
//!   costs) is
//!   `StaticAbility::AlternativeActivationCost`, chosen with
//!   `AlternativeCost::Allowed` as the ability is activated (extension
//!   point `mechanics::activation_cost_modifications`,
//!   [`alternative_cost`]).
//! - "Equip abilities you activate [that target this creature] cost {N}
//!   less to activate" and "this Equipment's equip abilities cost {N} less
//!   to activate" are `StaticAbility::EquipCostReduction`, applied
//!   with the chosen target by [`reduce_activation_cost`] (same extension
//!   point).

use crate::ability::{
    Ability, ActivatedAbility, ActivatedKeyword, Cost, KeywordAbility, StaticAbility,
};
use crate::action::{AlternativeCost, Payment};
use crate::effect::{Effect, Objects};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::event::{EventKind, GameEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::{GameState, ResolutionContext};
use crate::target::{Target, TargetSpec};

impl Ability {
    /// "Equip [cost]" (rule 702.6a).
    pub fn equip(cost: &str) -> Ability {
        Ability::Equip(ManaCost::parse(cost).expect("bad equip cost"))
    }

    /// "Equip planeswalker [cost]" (rule 702.6e).
    pub fn equip_planeswalker(cost: &str) -> Ability {
        Ability::EquipPlaneswalker(ManaCost::parse(cost).expect("bad equip cost"))
    }

    /// "Equip—[costs]" (rule 702.6a) with a cost that isn't only mana;
    /// `cost_text` is the cost as printed ("Sacrifice another nonland
    /// permanent"); `once_each_turn`: "Activate only once each turn"
    /// (602.5b).
    pub fn equip_with(costs: Vec<Cost>, cost_text: &str, once_each_turn: bool) -> Ability {
        let restriction = if once_each_turn {
            ". Activate only once each turn."
        } else {
            ""
        };
        Ability::EquipWith(ActivatedAbility {
            sorcery_speed: true,
            once_per_turn: once_each_turn,
            text: Some(format!("Equip—{cost_text}{restriction}")),
            ..ActivatedAbility::new(costs, vec![TargetSpec::creature().you_control()], attach())
        })
    }
}

fn attach() -> Effect {
    Effect::Attach {
        what: Objects::This,
        to: Objects::Target(0),
    }
}

/// Whether `ability` is an equip ability (rule 702.6a).
pub fn is_equip(ability: &Ability) -> bool {
    matches!(
        ability,
        Ability::Equip(_)
            | Ability::EquipQuality { .. }
            | Ability::EquipPlaneswalker(_)
            | Ability::EquipCostsLess { .. }
            | Ability::EquipWith(_)
    )
}

/// Rule 702.6e: whether the ability of `source` at `index` is an "equip
/// planeswalker" ability, whose Equipment is attached to a planeswalker as
/// though it were a creature (301.5c otherwise allows only creatures).
pub(crate) fn attaches_as_though_creature(
    s: &GameState,
    source: ObjectId,
    index: Option<usize>,
) -> bool {
    index.is_some_and(|i| {
        let ability = if s.object(source).is_some_and(|o| o.is_on_battlefield()) {
            s.ability_list(source).get(i).cloned()
        } else {
            s.last_known_object(source)
                .and_then(|o| o.card.abilities.get(i).cloned())
        };
        matches!(ability, Some(Ability::EquipPlaneswalker(_)))
    })
}

/// The activated ability an equip keyword stands for.
pub(crate) fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    let (cost, target) = match ability {
        // Rule 702.6a: "Equip [cost]" means "[Cost]: Attach this permanent to
        // target creature you control. Activate only as a sorcery."
        Ability::Equip(cost) | Ability::EquipCostsLess { cost, .. } => {
            (cost, TargetSpec::creature().you_control())
        }
        // Rule 702.6c: "Equip [quality] creature [cost]": the target must
        // also have the quality; 702.6d: any of several equip abilities
        // may be activated (each is its own ability).
        Ability::EquipQuality { cost, filter } => {
            (cost, TargetSpec::object(filter.clone().you_control()))
        }
        // Rule 702.6e: "equip planeswalker [cost]" targets a planeswalker
        // you control, attached as though it were a creature
        // (`attaches_as_though_creature`).
        Ability::EquipPlaneswalker(cost) => (
            cost,
            TargetSpec::object(
                crate::target::ObjectFilter::permanent()
                    .with_type(crate::card::CardType::Planeswalker)
                    .you_control(),
            ),
        ),
        // Rule 702.6a with a cost that isn't only mana: built whole.
        Ability::EquipWith(form) => return Some(form.clone()),
        _ => return None,
    };
    Some(ActivatedAbility {
        sorcery_speed: true,
        text: Some(match ability {
            Ability::EquipPlaneswalker(_) => format!("Equip planeswalker {cost}"),
            _ => format!("Equip {cost}"),
        }),
        ..ActivatedAbility::new(vec![Cost::Mana(cost.clone())], vec![target], attach())
    })
}

/// Rules 602.2b / 601.2f / 118.7a: "this ability costs {1} less to
/// activate for each ...", determined with the chosen targets.
pub(crate) fn reduce_activation_cost(
    s: &GameState,
    ability: &Ability,
    form: &mut ActivatedAbility,
    player: PlayerId,
    source: ObjectId,
    targets: &[Target],
) {
    if !is_equip(ability) {
        return;
    }
    let mut reduction = 0;
    if let Ability::EquipCostsLess { less, .. } = ability {
        let mut ctx = ResolutionContext::new(player, source);
        ctx.targets = targets.iter().copied().map(Some).collect();
        reduction += crate::engine::resolve::amount(s, &ctx, less).max(0) as u32;
    }
    // Rule 702.6a: "equip abilities you activate [that target ...] cost
    // {N} less to activate", from permanents the activating player
    // controls, judged with the chosen target.
    let _layers = s.layer_session();
    for src in s.static_sources().filter(|src| src.controller == player) {
        for st in s.active_statics(src) {
            if let StaticAbility::EquipCostReduction {
                targeting,
                equipment,
                amount,
            } = st
            {
                // "This Equipment's equip abilities": whose ability it is.
                let of_equipment = equipment.as_ref().is_none_or(|filter| {
                    crate::engine::targets::object_matches(
                        s,
                        filter,
                        source,
                        Asker::new(src.controller, Some(src.id)),
                    )
                });
                let applies = of_equipment
                    && targeting.as_ref().is_none_or(|filter| {
                        targets.iter().any(|t| match t {
                            Target::Object(id) => crate::engine::targets::object_matches(
                                s,
                                filter,
                                *id,
                                Asker::new(src.controller, Some(src.id)),
                            ),
                            _ => false,
                        })
                    });
                if applies {
                    reduction += amount;
                }
            }
        }
    }
    for cost in &mut form.costs {
        if let Cost::Mana(mana) = cost {
            crate::engine::casting::reduce_generic(mana, reduction);
        }
    }
}

impl StaticAbility {
    /// "You may pay [cost] rather than pay [keyword] costs" (rule 118.9):
    /// for the abilities of that keyword (`KeywordAbility::Equip`, `PowerUp`
    /// or `Cycling`) its controller activates.
    pub fn alternative_activation_cost(keyword: KeywordAbility, cost: &str) -> StaticAbility {
        StaticAbility::AlternativeActivationCost {
            keyword,
            cost: ManaCost::parse(cost).expect("bad alternative cost"),
            first_each_turn: false,
        }
    }

    /// "... of the first equip (or power-up) ability you activate each turn",
    /// "... of the first card you cycle each turn".
    pub fn first_each_turn(self) -> StaticAbility {
        match self {
            StaticAbility::AlternativeActivationCost { keyword, cost, .. } => {
                StaticAbility::AlternativeActivationCost {
                    keyword,
                    cost,
                    first_each_turn: true,
                }
            }
            other => panic!("first_each_turn follows an alternative cost, not {other:?}"),
        }
    }
}

/// Rule 118.9: the alternative cost a static ability of a permanent
/// `player` controls allows for a keyword ability (equip, cycling) they'd
/// activate now ("you may pay {0} rather than pay the equip cost of the
/// first equip ability you activate each turn"), if any.
pub fn alternative_available(
    s: &GameState,
    player: PlayerId,
    ability: &Ability,
) -> Option<ManaCost> {
    if !s.could_have_static(|st| matches!(st, StaticAbility::AlternativeActivationCost { .. })) {
        return None;
    }
    let _layers = s.layer_session();
    // Whether an ability of the keyword was activated earlier this turn,
    // also before the permanent with the static ability was there. Cycling a
    // card is activating its cycling ability (702.29a, 702.29e).
    let used_this_turn = |keyword: &KeywordAbility| {
        let used = |e: &GameEvent| match e {
            GameEvent::AbilityActivated {
                player: p,
                equip,
                keyword: activated,
                ..
            } if *p == player => match keyword {
                KeywordAbility::PowerUp => *activated == Some(ActivatedKeyword::PowerUp),
                KeywordAbility::Equip => *equip,
                _ => false,
            },
            GameEvent::Cycled { player: p, .. } => {
                *keyword == KeywordAbility::Cycling && *p == player
            }
            _ => false,
        };
        let events = &s.history.this_turn;
        events.any(EventKind::AbilityActivated, used) || events.any(EventKind::Cycled, used)
    };
    s.static_sources()
        .filter(|src| src.controller == player)
        .flat_map(|src| s.active_statics(src))
        .find_map(|st| match st {
            StaticAbility::AlternativeActivationCost {
                keyword,
                cost,
                first_each_turn,
            } if keyword.is(ability) && !(first_each_turn && used_this_turn(&keyword)) => {
                Some(cost)
            }
            _ => None,
        })
}

/// Rule 118.9: with `AlternativeCost::Allowed` in the payment, the keyword
/// ability's cost is replaced by the alternative cost a static ability
/// allows (118.9d: cost reductions and additions then apply to it); the
/// discard of cycling isn't part of the cycling cost (702.29a) and stays.
/// Returns whether an alternative cost was used.
pub(crate) fn alternative_cost(
    s: &GameState,
    ability: &Ability,
    form: &mut ActivatedAbility,
    player: PlayerId,
    payment: &Payment,
) -> Result<bool, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Allowed) {
        return Ok(false);
    }
    let Some(cost) = alternative_available(s, player, ability) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-alternative-ability-cost"),
        });
    };
    let cycling = matches!(ability, Ability::Cycling { .. });
    form.costs
        .retain(|c| cycling && matches!(c, Cost::DiscardThis));
    form.costs.insert(0, Cost::Mana(cost));
    Ok(true)
}
