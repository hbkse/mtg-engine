//! Impending (rule 702.176): "Impending N—[cost]" represents four
//! abilities: "You may choose to pay [cost] rather than pay this spell's
//! mana cost", "If you chose to pay this permanent's impending cost, it
//! enters with N time counters on it", "As long as this permanent's
//! impending cost was paid and it has a time counter on it, it's not a
//! creature", and "At the beginning of your end step, if this permanent's
//! impending cost was paid and it has a time counter on it, remove a time
//! counter from it."
//!
//! - The alternative cost (118.9, 601.2b / 601.2f-h, chosen with
//!   `AlternativeCost::Impending`): extension point
//!   `mechanics::alternative_cost` ([`cost`]). The spell keeps its mana
//!   value (118.9c) and is still a creature spell.
//! - The other three are ordinary abilities [`CardDefinition::impending`]
//!   adds with the keyword, each conditioned on
//!   `Condition::AlternativeCostPaid(AlternativeCost::Impending)` (the
//!   permanent remembers the cost paid for the spell it was, 400.7d): an
//!   "enters with counters" replacement (614.1c, 122.6a), a static ability
//!   that removes the creature type (613.1d: `CharacteristicChanges::lose_types`;
//!   its creature types go with it, 205.1a), and the end-step trigger with its intervening
//!   "if" (603.4).

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::action::AlternativeCost;
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use crate::error::InvalidAction;
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::ObjectFilter;

/// A time counter (rule 122.1).
fn time() -> CounterKind {
    CounterKind::Named("time".into())
}

impl CardDefinition {
    /// "Impending N—[cost]" (rule 702.176a): the keyword and the three
    /// abilities it represents besides the alternative cost.
    pub fn impending(self, n: u32, cost: &str) -> CardDefinition {
        let cost = ManaCost::parse(cost).expect("bad impending cost");
        let paid = || Condition::AlternativeCostPaid(AlternativeCost::Impending);
        let paid_with_time_counter = || {
            Condition::All(vec![
                paid(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counter(time()),
                },
            ])
        };
        let enters_with = Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: time(),
            count: Amount::Fixed(n.min(i32::MAX as u32) as i32),
            condition: Some(paid()),
        });
        let not_a_creature = Ability::as_long_as(
            paid_with_time_counter(),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    lose_types: vec![CardType::Creature],
                    ..CharacteristicChanges::default()
                },
            },
        );
        let remove = Ability::triggered_if(
            Trigger::step_begins(crate::turn::Step::End, Who::You),
            paid_with_time_counter(),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: time(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(&format!("Impending {n}—{cost}"));
        self.with_ability(Ability::Impending { count: n, cost })
            .with_ability(enters_with)
            .with_ability(not_a_creature)
            .with_ability(remove)
    }
}

/// Rule 702.176a: the impending cost replaces the mana cost (118.9a).
pub(crate) fn cost(abilities: &[Ability]) -> Result<ManaCost, InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::Impending { cost, .. } => Some(cost.clone()),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-impending"),
        })
}
