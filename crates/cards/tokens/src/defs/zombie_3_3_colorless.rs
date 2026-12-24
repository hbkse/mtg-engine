use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 3/3 colorless Zombie artifact creature token.
pub fn token() -> CardDefinition {
    creature("Zombie", &[], &["Zombie"], 3, 3).also_type(CardType::Artifact)
}
