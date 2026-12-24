use crate::ids::RHOX_BRUTE;
use mtg_engine_core::card::*;

// Rhox Brute:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_BRUTE,
        "Rhox Brute",
        "{2}{R}{G}",
        &["Rhino", "Warrior"],
        4,
        4,
    )
}
