use crate::ids::DREG_REAVER;
use mtg_engine_core::card::CardDefinition;

// Dreg Reaver:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREG_REAVER,
        "Dreg Reaver",
        "{4}{B}",
        &["Zombie", "Beast"],
        4,
        3,
    )
}
