use crate::ids::TRAINED_JACKAL;
use mtg_engine_core::card::CardDefinition;

// Trained Jackal: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAINED_JACKAL, "Trained Jackal", "{G}", &["Jackal"], 1, 2)
}
