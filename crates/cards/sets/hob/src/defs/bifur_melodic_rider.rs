use crate::ids::BIFUR_MELODIC_RIDER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bifur, Melodic Rider: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// Whenever Bifur enters or attacks, put a +1/+1 counter on target creature.
// As long as you have an enduring story, if a triggered ability of a Dwarf you control triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIFUR_MELODIC_RIDER,
        "Bifur, Melodic Rider",
        "{4}{R/W}{R/W}",
        &["Dwarf", "Bard"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Bifur enters or attacks, put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent().subtype("Dwarf").you_control(),
            cause: None,
        },
    ))
}
