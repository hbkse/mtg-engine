use crate::ids::HARRIER_NAGA;
use mtg_engine_core::card::*;

// Harrier Naga:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARRIER_NAGA,
        "Harrier Naga",
        "{2}{G}",
        &["Snake", "Warrior"],
        3,
        3,
    )
}
