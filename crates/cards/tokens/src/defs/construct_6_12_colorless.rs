use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 6/12 colorless Construct artifact creature token with trample.
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 6, 12)
        .also_type(CardType::Artifact)
        .with_keywords(&[Trample])
}
