use crate::ids::WALL_OF_ICE;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;

// Wall of Ice: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_ICE, "Wall of Ice", "{2}{G}", &["Wall"], 0, 7)
        .with_keywords(&[Defender])
}
