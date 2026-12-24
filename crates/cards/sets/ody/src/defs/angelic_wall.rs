use crate::ids::ANGELIC_WALL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Angelic Wall: Defender (This creature can't attack.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGELIC_WALL, "Angelic Wall", "{1}{W}", &["Wall"], 0, 4)
        .with_keywords(&[Defender, Flying])
}
