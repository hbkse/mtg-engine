use crate::helpers::*;
use crate::ids::ZULAPORT_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Zulaport Cutthroat: Whenever this creature or another creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZULAPORT_CUTTHROAT,
        "Zulaport Cutthroat",
        "{1}{B}",
        &["Human", "Rogue", "Ally"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::dies(this_or(creatures_you_control())), vec![], drain(1))
            .with_text("Whenever this creature or another creature you control dies, each opponent loses 1 life and you gain 1 life."),
    )
}
