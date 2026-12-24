use crate::ids::STONE_THROWING_DEVILS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Stone-Throwing Devils: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_THROWING_DEVILS,
        "Stone-Throwing Devils",
        "{B}",
        &["Devil"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
