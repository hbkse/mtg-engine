use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 4/4 colorless Construct artifact creature token.
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 4, 4).also_type(CardType::Artifact)
}
