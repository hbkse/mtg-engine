use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

pub fn token() -> CardDefinition {
    creature("Robot Villain", &[], &["Robot", "Villain"], 2, 2).also_type(CardType::Artifact)
}
