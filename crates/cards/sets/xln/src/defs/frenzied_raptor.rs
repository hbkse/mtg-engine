use crate::ids::FRENZIED_RAPTOR;
use mtg_engine_core::card::*;

// Frenzied Raptor:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_RAPTOR,
        "Frenzied Raptor",
        "{2}{R}",
        &["Dinosaur"],
        4,
        2,
    )
}
