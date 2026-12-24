use crate::ids::TUSKED_COLOSSODON;
use mtg_engine_core::card::*;

// Tusked Colossodon:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUSKED_COLOSSODON,
        "Tusked Colossodon",
        "{4}{G}{G}",
        &["Beast"],
        6,
        5,
    )
}
