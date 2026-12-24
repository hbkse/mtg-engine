use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue and green Snake creature token.
pub fn token() -> CardDefinition {
    creature("Snake", &[Color::Blue, Color::Green], &["Snake"], 1, 1)
}
