use crate::helpers::*;
use crate::ids::QUARANTINE_FIELD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quarantine Field: This enchantment enters with X isolation counters on it.
// When this enchantment enters, for each isolation counter on it, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    let isolation = || CounterKind::Named("isolation".into());
    CardDefinition::enchantment(QUARANTINE_FIELD, "Quarantine Field", "{X}{X}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: isolation(),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls()).up_to(
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(isolation()),
                    },
                )],
                // Rule 610.3: until this enchantment leaves the battlefield.
                Effect::ExileUntilLeaves {
                    what: Objects::EachTarget,
                    until: Objects::This,
                },
            )
            .with_text("When this enchantment enters, for each isolation counter on it, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield."),
        )
}
