use crate::ids::SPINED_WURM;
use mtg_engine_core::card::CardDefinition;

// Spined Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINED_WURM, "Spined Wurm", "{4}{G}", &["Wurm"], 5, 4)
}
