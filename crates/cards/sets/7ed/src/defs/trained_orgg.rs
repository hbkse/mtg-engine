use crate::ids::TRAINED_ORGG;
use mtg_engine_core::card::CardDefinition;

// Trained Orgg: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAINED_ORGG, "Trained Orgg", "{6}{R}", &["Orgg"], 6, 6)
}
