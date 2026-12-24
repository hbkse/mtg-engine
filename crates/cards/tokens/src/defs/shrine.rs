use mtg_engine_core::card::{CardDefinition, CardType};

use crate::tokens::creature;

/// A 1/1 colorless Shrine enchantment creature token.
pub fn token() -> CardDefinition {
    creature("Shrine", &[], &["Shrine"], 1, 1).also_type(CardType::Enchantment)
}
