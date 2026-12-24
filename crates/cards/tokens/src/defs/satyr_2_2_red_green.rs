use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red and green Satyr creature token.
pub fn token() -> CardDefinition {
    creature("Satyr", &[Color::Red, Color::Green], &["Satyr"], 2, 2)
}
