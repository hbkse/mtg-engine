use crate::ids::GARRUKS_COMPANION;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

// Garruk's Companion: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRUKS_COMPANION,
        "Garruk's Companion",
        "{G}{G}",
        &["Beast"],
        3,
        2,
    )
    .with_keywords(&[Trample])
}
