use crate::ids::BARBTOOTH_WURM;
use mtg_engine_core::card::CardDefinition;

// Barbtooth Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBTOOTH_WURM, "Barbtooth Wurm", "{5}{G}", &["Wurm"], 6, 4)
}
