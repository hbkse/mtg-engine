use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Ape creature token.
pub fn token() -> CardDefinition {
    creature("Ape", &[Color::Green], &["Ape"], 3, 3)
}
