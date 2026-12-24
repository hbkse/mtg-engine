use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 1/1 colorless Borg artifact creature token.
pub fn token() -> CardDefinition {
    creature("Borg", &[], &["Borg"], 1, 1).also_type(CardType::Artifact)
}
