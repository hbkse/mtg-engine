use crate::ids::WALL_OF_WOOD;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;

// Wall of Wood: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_WOOD, "Wall of Wood", "{G}", &["Wall"], 0, 3)
        .with_keywords(&[Defender])
}
