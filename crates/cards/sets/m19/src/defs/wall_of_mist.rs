use crate::ids::WALL_OF_MIST;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wall of Mist: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_MIST, "Wall of Mist", "{1}{U}", &["Wall"], 0, 5)
        .with_keywords(&[Defender])
}
