use crate::ids::COLOSSAL_DREADMAW;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Colossal Dreadmaw: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSAL_DREADMAW,
        "Colossal Dreadmaw",
        "{4}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Trample])
}
