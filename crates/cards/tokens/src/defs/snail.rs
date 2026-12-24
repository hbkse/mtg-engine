use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Snail creature token.
pub fn token() -> CardDefinition {
    creature("Snail", &[Color::Black], &["Snail"], 1, 1)
}
