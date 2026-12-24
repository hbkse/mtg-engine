use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 3/4 colorless Gargoyle artifact creature token with flying.
pub fn token() -> CardDefinition {
    creature("Gargoyle", &[], &["Gargoyle"], 3, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
