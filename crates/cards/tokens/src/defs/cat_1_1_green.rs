use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Cat creature token.
pub fn token() -> CardDefinition {
    creature("Cat", &[Color::Green], &["Cat"], 1, 1)
}
