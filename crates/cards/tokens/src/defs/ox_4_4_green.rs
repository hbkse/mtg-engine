use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 green Ox creature token.
pub fn token() -> CardDefinition {
    creature("Ox", &[Color::Green], &["Ox"], 4, 4)
}
