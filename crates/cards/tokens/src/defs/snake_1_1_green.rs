use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Snake creature token.
pub fn token() -> CardDefinition {
    creature("Snake", &[Color::Green], &["Snake"], 1, 1)
}
