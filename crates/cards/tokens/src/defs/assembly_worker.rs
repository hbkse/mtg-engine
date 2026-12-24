use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 2/2 colorless Assembly-Worker artifact creature token.
pub fn token() -> CardDefinition {
    creature("Assembly-Worker", &[], &["Assembly-Worker"], 2, 2).also_type(CardType::Artifact)
}
