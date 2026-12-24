use crate::ids::WALL_OF_STONE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wall of Stone: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_STONE, "Wall of Stone", "{1}{R}{R}", &["Wall"], 0, 8)
        .with_keywords(&[Defender])
}
