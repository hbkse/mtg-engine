use crate::ids::RIVER_KAIJIN;
use mtg_engine_core::card::CardDefinition;

// River Kaijin: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_KAIJIN, "River Kaijin", "{2}{U}", &["Spirit"], 1, 4)
}
