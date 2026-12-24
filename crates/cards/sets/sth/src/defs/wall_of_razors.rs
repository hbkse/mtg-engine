use crate::ids::WALL_OF_RAZORS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Razors: Defender (This creature can't attack.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_RAZORS, "Wall of Razors", "{1}{R}", &["Wall"], 4, 1)
        .with_keywords(&[Keyword::Defender])
        .with_keywords(&[Keyword::FirstStrike])
}
