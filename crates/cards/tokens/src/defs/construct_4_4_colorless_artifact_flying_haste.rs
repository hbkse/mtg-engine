use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::{CardDefinition, CardType};

/// "A 4/4 colorless Construct artifact creature token with flying and haste".
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying, Haste])
}
