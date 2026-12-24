use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 black Cat creature token.
pub fn token() -> CardDefinition {
    creature("Cat", &[Color::Black], &["Cat"], 2, 1)
}
