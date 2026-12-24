use crate::ids::WALL_OF_TORCHES;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wall of Torches: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_TORCHES,
        "Wall of Torches",
        "{1}{R}",
        &["Wall"],
        4,
        1,
    )
    .with_keywords(&[Defender])
}
