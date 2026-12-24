use crate::ids::BOGSTOMPER;
use mtg_engine_core::card::CardDefinition;

// Bogstomper: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOGSTOMPER, "Bogstomper", "{4}{B}{B}", &["Beast"], 6, 5)
}
