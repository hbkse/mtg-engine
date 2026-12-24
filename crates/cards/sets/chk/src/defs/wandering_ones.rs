use crate::ids::WANDERING_ONES;
use mtg_engine_core::card::CardDefinition;

// Wandering Ones: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANDERING_ONES, "Wandering Ones", "{U}", &["Spirit"], 1, 1)
}
