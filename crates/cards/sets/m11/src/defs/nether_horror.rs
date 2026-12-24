use crate::ids::NETHER_HORROR;
use mtg_engine_core::card::CardDefinition;

// Nether Horror: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NETHER_HORROR, "Nether Horror", "{3}{B}", &["Horror"], 4, 2)
}
