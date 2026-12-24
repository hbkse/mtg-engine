use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 6/6 colorless Beast artifact creature token.
pub fn token() -> CardDefinition {
    creature("Beast", &[], &["Beast"], 6, 6).also_type(CardType::Artifact)
}
