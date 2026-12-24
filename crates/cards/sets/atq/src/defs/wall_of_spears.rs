use crate::ids::WALL_OF_SPEARS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Wall of Spears: Defender (This creature can't attack.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_SPEARS, "Wall of Spears", "{3}", &["Wall"], 2, 3)
        .also_type(Artifact)
        .with_keywords(&[Defender, FirstStrike])
}
