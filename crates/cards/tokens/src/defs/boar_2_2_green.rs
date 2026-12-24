use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Boar creature token.
pub fn token() -> CardDefinition {
    creature("Boar", &[Color::Green], &["Boar"], 2, 2)
}
