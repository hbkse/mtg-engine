use crate::ids::WALL_OF_SWORDS;
use mtg_engine_core::ability::Keyword::{Defender, Flying};
use mtg_engine_core::card::CardDefinition;

// Wall of Swords: Defender (This creature can't attack.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_SWORDS, "Wall of Swords", "{3}{W}", &["Wall"], 3, 5)
        .with_keywords(&[Defender, Flying])
}
