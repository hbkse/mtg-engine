use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 3/3 colorless Robot artifact creature token.
pub fn token() -> CardDefinition {
    creature("Robot", &[], &["Robot"], 3, 3).also_type(CardType::Artifact)
}
