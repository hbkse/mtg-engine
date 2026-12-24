use crate::ids::PLATED_WURM;
use mtg_engine_core::card::CardDefinition;

// Plated Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLATED_WURM, "Plated Wurm", "{4}{G}", &["Wurm"], 4, 5)
}
