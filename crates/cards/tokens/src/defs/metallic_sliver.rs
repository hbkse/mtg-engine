use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 1/1 colorless Sliver artifact creature token named Metallic Sliver.
pub fn token() -> CardDefinition {
    creature("Metallic Sliver", &[], &["Sliver"], 1, 1).also_type(CardType::Artifact)
}
