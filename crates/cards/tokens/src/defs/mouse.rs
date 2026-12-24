use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Mouse creature token.
pub fn token() -> CardDefinition {
    creature("Mouse", &[Color::White], &["Mouse"], 1, 1)
}
