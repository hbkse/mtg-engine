use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 9/9 colorless Golem artifact creature token.
pub fn token() -> CardDefinition {
    creature("Golem", &[], &["Golem"], 9, 9).also_type(CardType::Artifact)
}
