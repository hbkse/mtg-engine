use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 4/4 colorless Golem artifact creature token.
pub fn token() -> CardDefinition {
    creature("Golem", &[], &["Golem"], 4, 4).also_type(CardType::Artifact)
}
