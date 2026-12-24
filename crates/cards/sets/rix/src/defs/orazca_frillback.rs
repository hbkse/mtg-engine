use crate::ids::ORAZCA_FRILLBACK;
use mtg_engine_core::card::CardDefinition;

// Orazca Frillback:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAZCA_FRILLBACK,
        "Orazca Frillback",
        "{2}{G}",
        &["Dinosaur"],
        4,
        2,
    )
}
