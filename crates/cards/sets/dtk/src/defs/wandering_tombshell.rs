use crate::ids::WANDERING_TOMBSHELL;
use mtg_engine_core::card::*;

// Wandering Tombshell:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_TOMBSHELL,
        "Wandering Tombshell",
        "{3}{B}",
        &["Zombie", "Turtle"],
        1,
        6,
    )
}
