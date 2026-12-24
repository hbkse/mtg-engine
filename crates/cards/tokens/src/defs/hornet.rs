use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 1/1 colorless Insect artifact creature token with flying and haste
/// named Hornet.
pub fn token() -> CardDefinition {
    creature("Hornet", &[], &["Insect"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
