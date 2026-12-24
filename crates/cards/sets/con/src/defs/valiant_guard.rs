use crate::ids::VALIANT_GUARD;
use mtg_engine_core::card::*;

// Valiant Guard:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALIANT_GUARD,
        "Valiant Guard",
        "{W}",
        &["Human", "Soldier"],
        0,
        3,
    )
}
