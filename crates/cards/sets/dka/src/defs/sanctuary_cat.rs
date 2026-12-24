use crate::ids::SANCTUARY_CAT;
use mtg_engine_core::card::CardDefinition;

// Sanctuary Cat:
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANCTUARY_CAT, "Sanctuary Cat", "{W}", &["Cat"], 1, 2)
}
