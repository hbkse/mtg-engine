use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 3/3 colorless Illusion artifact creature token.
pub fn token() -> CardDefinition {
    creature("Illusion", &[], &["Illusion"], 3, 3).also_type(CardType::Artifact)
}
