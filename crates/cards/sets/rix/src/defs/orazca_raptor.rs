use crate::ids::ORAZCA_RAPTOR;
use mtg_engine_core::card::CardDefinition;

// Orazca Raptor:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAZCA_RAPTOR,
        "Orazca Raptor",
        "{2}{R}{R}",
        &["Dinosaur"],
        3,
        4,
    )
}
