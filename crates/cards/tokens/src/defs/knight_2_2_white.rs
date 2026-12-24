use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Knight creature token.
pub fn token() -> CardDefinition {
    creature("Knight", &[Color::White], &["Knight"], 2, 2)
}
