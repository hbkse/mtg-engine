use crate::ids::EXPEDITION_ENVOY;
use mtg_engine_core::card::CardDefinition;

// Expedition Envoy: vanilla 2/1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPEDITION_ENVOY,
        "Expedition Envoy",
        "{W}",
        &["Human", "Scout", "Ally"],
        2,
        1,
    )
}
