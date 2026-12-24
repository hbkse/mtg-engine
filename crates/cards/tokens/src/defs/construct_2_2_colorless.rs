use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 2/2 colorless Construct artifact creature token.
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 2, 2).also_type(CardType::Artifact)
}
