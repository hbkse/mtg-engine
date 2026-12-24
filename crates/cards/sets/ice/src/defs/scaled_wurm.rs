use crate::ids::SCALED_WURM;
use mtg_engine_core::card::CardDefinition;

// Scaled Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCALED_WURM, "Scaled Wurm", "{7}{G}", &["Wurm"], 7, 6)
}
