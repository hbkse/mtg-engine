use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Voja: a legendary 2/2 green and white Wolf creature token.
pub fn token() -> CardDefinition {
    creature("Voja", &[Color::Green, Color::White], &["Wolf"], 2, 2).legendary()
}
