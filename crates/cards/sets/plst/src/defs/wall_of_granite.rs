use crate::ids::WALL_OF_GRANITE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Granite: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_GRANITE,
        "Wall of Granite",
        "{2}{R}",
        &["Wall"],
        0,
        7,
    )
    .with_keywords(&[Keyword::Defender])
}
