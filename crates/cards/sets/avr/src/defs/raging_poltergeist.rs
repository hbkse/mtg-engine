use crate::ids::RAGING_POLTERGEIST;
use mtg_engine_core::card::*;

// Raging Poltergeist
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_POLTERGEIST,
        "Raging Poltergeist",
        "{4}{R}",
        &["Spirit"],
        6,
        1,
    )
}
