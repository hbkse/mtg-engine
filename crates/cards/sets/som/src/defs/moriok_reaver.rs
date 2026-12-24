use crate::ids::MORIOK_REAVER;
use mtg_engine_core::card::CardDefinition;

// Moriok Reaver:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORIOK_REAVER,
        "Moriok Reaver",
        "{2}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
}
