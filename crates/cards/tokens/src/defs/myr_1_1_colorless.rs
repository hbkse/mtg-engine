use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

pub fn token() -> CardDefinition {
    creature("Myr", &[], &["Myr"], 1, 1).also_type(CardType::Artifact)
}
