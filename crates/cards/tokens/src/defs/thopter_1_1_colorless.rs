use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 1/1 colorless Thopter artifact creature token with flying".
pub fn token() -> CardDefinition {
    creature("Thopter", &[], &["Thopter"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
