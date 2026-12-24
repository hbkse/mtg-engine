use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Halfling creature token.
pub fn token() -> CardDefinition {
    creature("Halfling", &[Color::White], &["Halfling"], 1, 1)
}
