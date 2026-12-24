use crate::ids::ROTTING_FENSNAKE;
use mtg_engine_core::card::*;

// Rotting Fensnake
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTING_FENSNAKE,
        "Rotting Fensnake",
        "{3}{B}",
        &["Zombie", "Snake"],
        5,
        1,
    )
}
