use crate::ids::ROOTBREAKER_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rootbreaker Wurm: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOTBREAKER_WURM,
        "Rootbreaker Wurm",
        "{5}{G}{G}",
        &["Wurm"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
}
