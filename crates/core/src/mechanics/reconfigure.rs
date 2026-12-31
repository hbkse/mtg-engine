//! Reconfigure (rule 702.151).
//!
//! Rule 702.151a: "Reconfigure [cost]" represents two activated abilities:
//! "[Cost]: Attach this permanent to another target creature you control.
//! Activate only as a sorcery" and "[Cost]: Unattach this permanent.
//! Activate only if this permanent is attached to a creature and only as a
//! sorcery." Each is an `Ability::Reconfigure` (`unattach` tells them
//! apart), a keyword that is an activated ability: its form comes from
//! [`activated_form`] through the extension point
//! `mechanics::activated_form`. A card gets both with
//! [`CardDefinition::with_reconfigure`].
//!
//! Rule 301.5c: an Equipment that's also a creature can't equip a creature
//! unless it has reconfigure ([`has_reconfigure`], asked by `equip::can_attach`).
//! Once attached it's no longer a creature (below); one that somehow still
//! is (an effect with a later timestamp made it one) can't equip, and the
//! 704.5n state-based action unattaches it.
//!
//! Rule 702.151b: attaching an Equipment with reconfigure to another
//! creature makes it stop being a creature until it becomes unattached
//! from that creature. That's an effect of the rules, not of an ability
//! (losing its abilities doesn't end it): as it becomes attached
//! ([`became_attached`], called from `zones::attach`), a layer 4 effect
//! removing the creature type starts, with its own timestamp, lasting
//! while it stays attached (`Duration::WhileAttached`).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::card::{CardDefinition, CardType};
use crate::effect::{CharacteristicChanges, Condition, Effect, Objects};
use crate::i18n::tr;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::{ContinuousEffect, ContinuousEffectKind, Duration, GameState};
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// Reconfigure [cost] (rule 702.151a): its two activated abilities,
    /// attach and unattach.
    pub fn reconfigure(cost: &str) -> [Ability; 2] {
        let cost = ManaCost::parse(cost).expect("bad reconfigure cost");
        [false, true].map(|unattach| Ability::Reconfigure {
            cost: cost.clone(),
            other: vec![],
            unattach,
        })
    }
}

/// "Reconfigure [cost]", or "Reconfigure—[costs]" with parts that aren't
/// mana.
pub(crate) fn describe(cost: &ManaCost, other: &[Cost]) -> String {
    if other.is_empty() {
        tr!("ability-reconfigure", cost = cost.to_string())
    } else {
        let costs = crate::queries::describe::costs_list(&costs(cost, other));
        tr!("ability-reconfigure-with", costs = costs)
    }
}

/// Everything the cost asks for.
fn costs(cost: &ManaCost, other: &[Cost]) -> Vec<Cost> {
    let mana = (other.is_empty() || !cost.symbols.is_empty()).then(|| Cost::Mana(cost.clone()));
    mana.into_iter().chain(other.iter().cloned()).collect()
}

impl CardDefinition {
    /// "Reconfigure [cost]" (rule 702.151a): adds both of its abilities.
    pub fn with_reconfigure(mut self, cost: &str) -> Self {
        self.abilities.extend(Ability::reconfigure(cost));
        self
    }

    /// "Reconfigure—[costs]" (rule 702.151a), where the cost isn't only
    /// mana.
    pub fn with_reconfigure_costs(mut self, costs: Vec<Cost>) -> Self {
        self.abilities
            .extend([false, true].map(|unattach| Ability::Reconfigure {
                cost: ManaCost::default(),
                other: costs.clone(),
                unattach,
            }));
        self
    }
}

/// Rule 702.151a: the activated ability each half of reconfigure stands
/// for.
pub(crate) fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    let Ability::Reconfigure {
        cost,
        other,
        unattach,
    } = ability
    else {
        return None;
    };
    let text = Some(if other.is_empty() {
        format!("Reconfigure {cost}")
    } else {
        describe(cost, other)
    });
    let costs = costs(cost, other);
    Some(if *unattach {
        // "Unattach this permanent. Activate only if this permanent is
        // attached to a creature and only as a sorcery."
        ActivatedAbility {
            sorcery_speed: true,
            text,
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().attached_to(ObjectFilter::creature()),
            }),
            ..ActivatedAbility::new(costs, vec![], Effect::Unattach(Objects::This))
        }
    } else {
        // "Attach this permanent to another target creature you control.
        // Activate only as a sorcery."
        ActivatedAbility {
            sorcery_speed: true,
            text,
            ..ActivatedAbility::new(
                costs,
                vec![TargetSpec::creature().you_control().other()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
        }
    })
}

/// Whether `id` has reconfigure now (rule 301.5c's exception).
pub(crate) fn has_reconfigure(s: &GameState, id: ObjectId) -> bool {
    s.ability_list(id)
        .iter()
        .any(|a| matches!(a, Ability::Reconfigure { .. }))
}

/// Rule 702.151b: `what` has just become attached to `to`. If it's an
/// Equipment with reconfigure and `to` is another creature, it stops being
/// a creature until it becomes unattached from it.
pub(crate) fn became_attached(s: &mut GameState, what: ObjectId, to: ObjectId) {
    let equipment = s
        .characteristics_arc(what)
        .is_some_and(|c| c.is_equipment());
    if !equipment || what == to || !s.is_creature(to) || !has_reconfigure(s, what) {
        return;
    }
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let origin = s.resolving_origin();
    s.continuous_effects.push(ContinuousEffect {
        origin,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            lose_types: vec![CardType::Creature],
            ..Default::default()
        }),
        affected: vec![what],
        duration: Duration::WhileAttached(what),
        timestamp,
        key: None,
    });
}
