use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/4 white Ox creature token.
pub fn token() -> CardDefinition {
    creature("Ox", &[Color::White], &["Ox"], 2, 4)
}
