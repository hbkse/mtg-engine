use crate::ids::WALL_OF_HEAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wall of Heat: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_HEAT, "Wall of Heat", "{2}{R}", &["Wall"], 2, 6)
        .with_keywords(&[Keyword::Defender])
}
