use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Cat creature token.
pub fn token() -> CardDefinition {
    creature("Cat", &[Color::Green], &["Cat"], 2, 2)
}
