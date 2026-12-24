use crate::ids::FALKENRATH_REAVER;
use mtg_engine_core::card::CardDefinition;

// Falkenrath Reaver:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_REAVER,
        "Falkenrath Reaver",
        "{1}{R}",
        &["Vampire"],
        2,
        2,
    )
}
