use crate::ids::CRAW_WURM;
use mtg_engine_core::card::CardDefinition;

// Craw Wurm: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRAW_WURM, "Craw Wurm", "{4}{G}{G}", &["Wurm"], 6, 4)
}
