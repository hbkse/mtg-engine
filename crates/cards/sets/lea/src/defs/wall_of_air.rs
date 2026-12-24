use crate::ids::WALL_OF_AIR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Wall of Air: Defender, flying (This creature can't attack, and it can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_AIR, "Wall of Air", "{1}{U}{U}", &["Wall"], 1, 5)
        .with_keywords(&[Defender, Flying])
}
