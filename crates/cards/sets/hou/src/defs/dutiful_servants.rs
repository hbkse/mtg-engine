use crate::ids::DUTIFUL_SERVANTS;
use mtg_engine_core::card::*;

// Dutiful Servants:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUTIFUL_SERVANTS,
        "Dutiful Servants",
        "{3}{W}",
        &["Zombie"],
        2,
        5,
    )
}
