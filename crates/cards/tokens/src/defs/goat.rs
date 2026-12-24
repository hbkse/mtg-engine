use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 white Goat creature token.
pub fn token() -> CardDefinition {
    creature("Goat", &[Color::White], &["Goat"], 0, 1)
}
