use crate::ids::GOLGARI_LONGLEGS;
use mtg_engine_core::card::CardDefinition;

// Golgari Longlegs:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_LONGLEGS,
        "Golgari Longlegs",
        "{3}{B/G}{B/G}",
        &["Insect"],
        5,
        4,
    )
}
