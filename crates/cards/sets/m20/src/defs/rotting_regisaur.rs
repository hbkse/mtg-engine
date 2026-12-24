use crate::helpers::*;
use crate::ids::ROTTING_REGISAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Rotting Regisaur: At the beginning of your upkeep, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTING_REGISAUR,
        "Rotting Regisaur",
        "{2}{B}",
        &["Zombie", "Dinosaur"],
        7,
        6,
    )
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], discard(1))
            .with_text("At the beginning of your upkeep, discard a card."),
    )
}
