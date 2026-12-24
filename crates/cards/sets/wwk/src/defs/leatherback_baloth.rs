use crate::ids::LEATHERBACK_BALOTH;
use mtg_engine_core::card::*;

// Leatherback Baloth:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEATHERBACK_BALOTH,
        "Leatherback Baloth",
        "{G}{G}{G}",
        &["Beast"],
        4,
        5,
    )
}
