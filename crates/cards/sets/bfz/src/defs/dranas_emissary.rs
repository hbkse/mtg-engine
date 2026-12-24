use crate::helpers::*;
use crate::ids::DRANAS_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Drana's Emissary: Flying
// At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANAS_EMISSARY,
        "Drana's Emissary",
        "{1}{W}{B}",
        &["Vampire", "Cleric", "Ally"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], drain(1)).with_text(
            "At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.",
        ),
    )
}
