use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 4/3 colorless Spacecraft Illusion artifact creature token with flying.
pub fn token() -> CardDefinition {
    creature(
        "Spacecraft Illusion",
        &[],
        &["Spacecraft", "Illusion"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
}
