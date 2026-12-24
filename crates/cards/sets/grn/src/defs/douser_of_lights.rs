use crate::ids::DOUSER_OF_LIGHTS;
use mtg_engine_core::card::CardDefinition;

// Douser of Lights:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOUSER_OF_LIGHTS,
        "Douser of Lights",
        "{4}{B}",
        &["Horror"],
        4,
        5,
    )
}
