use crate::ids::RAPTOR_COMPANION;
use mtg_engine_core::card::CardDefinition;

// Raptor Companion:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPTOR_COMPANION,
        "Raptor Companion",
        "{1}{W}",
        &["Dinosaur"],
        3,
        1,
    )
}
