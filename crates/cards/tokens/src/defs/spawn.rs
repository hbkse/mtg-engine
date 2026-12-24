use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 red Spawn creature token.
pub fn token() -> CardDefinition {
    creature("Spawn", &[Color::Red], &["Spawn"], 3, 3)
}
