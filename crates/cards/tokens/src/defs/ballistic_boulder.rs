use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 2/1 colorless Construct artifact creature token with flying named
/// Ballistic Boulder".
pub fn token() -> CardDefinition {
    creature("Ballistic Boulder", &[], &["Construct"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
