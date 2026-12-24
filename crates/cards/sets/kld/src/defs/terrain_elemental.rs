use crate::ids::TERRAIN_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Terrain Elemental:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRAIN_ELEMENTAL,
        "Terrain Elemental",
        "{1}{G}",
        &["Elemental"],
        3,
        2,
    )
}
