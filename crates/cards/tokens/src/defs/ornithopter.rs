use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 0/2 colorless Thopter artifact creature token with flying named
/// Ornithopter".
pub fn token() -> CardDefinition {
    creature("Ornithopter", &[], &["Thopter"], 0, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
