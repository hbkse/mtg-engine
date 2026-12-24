use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 2/2 colorless Scarecrow artifact creature token.
pub fn token() -> CardDefinition {
    creature("Scarecrow", &[], &["Scarecrow"], 2, 2).also_type(CardType::Artifact)
}
