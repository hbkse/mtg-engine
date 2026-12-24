use crate::ids::PANTHER_HABIT;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Panther Habit: If equipped creature would be dealt damage, prevent that damage and put that many +1/+1 counters on it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANTHER_HABIT, "Panther Habit", "{4}")
        .with_subtypes(&["Equipment"])
        // Rule 615.5: the counters are the prevention effect's additional
        // effect, "that many" being the damage prevented, "it" the creature
        // it would have been dealt to.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })),
        }))
        .with_ability(Ability::equip("{2}"))
}
