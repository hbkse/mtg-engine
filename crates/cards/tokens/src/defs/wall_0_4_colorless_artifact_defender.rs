use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 0/4 colorless Wall artifact creature token with defender.
pub fn token() -> CardDefinition {
    creature("Wall", &[], &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
}
