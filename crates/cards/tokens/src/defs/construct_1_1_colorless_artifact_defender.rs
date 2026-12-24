use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 1/1 colorless Construct artifact creature token with defender.
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
}
