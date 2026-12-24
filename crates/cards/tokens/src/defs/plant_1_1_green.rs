use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Plant creature token.
pub fn token() -> CardDefinition {
    creature("Plant", &[Color::Green], &["Plant"], 1, 1)
}
