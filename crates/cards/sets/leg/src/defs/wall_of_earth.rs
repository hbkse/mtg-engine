use crate::ids::WALL_OF_EARTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Earth: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_EARTH, "Wall of Earth", "{1}{R}", &["Wall"], 0, 6)
        .with_keywords(&[Keyword::Defender])
}
