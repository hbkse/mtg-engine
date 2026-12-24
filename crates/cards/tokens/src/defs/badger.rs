use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Badger creature token.
pub fn token() -> CardDefinition {
    creature("Badger", &[Color::Green], &["Badger"], 3, 3)
}
