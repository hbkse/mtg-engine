use crate::helpers::*;
use crate::ids::TENURED_INKCASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Tenured Inkcaster: When this creature enters, put a +1/+1 counter on target creature.
// Whenever a creature you control with a +1/+1 counter on it attacks, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENURED_INKCASTER,
        "Tenured Inkcaster",
        "{4}{B}",
        &["Vampire", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
            vec![],
            drain(1),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it attacks, each opponent loses 1 life and you gain 1 life."),
    )
}
