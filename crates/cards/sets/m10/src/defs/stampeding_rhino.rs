use crate::ids::STAMPEDING_RHINO;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Stampeding Rhino: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAMPEDING_RHINO,
        "Stampeding Rhino",
        "{4}{G}",
        &["Rhino"],
        4,
        4,
    )
    .with_keywords(&[Trample])
}
