use crate::ids::SPAWN_OF_RIX_MAADI;
use mtg_engine_core::card::CardDefinition;

// Spawn of Rix Maadi: Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWN_OF_RIX_MAADI,
        "Spawn of Rix Maadi",
        "{3}{B}{R}",
        &["Horror"],
        5,
        3,
    )
    .unleash()
}
