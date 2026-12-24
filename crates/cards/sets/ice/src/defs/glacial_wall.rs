use crate::ids::GLACIAL_WALL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Glacial Wall: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLACIAL_WALL, "Glacial Wall", "{2}{U}", &["Wall"], 0, 7)
        .with_keywords(&[Defender])
}
