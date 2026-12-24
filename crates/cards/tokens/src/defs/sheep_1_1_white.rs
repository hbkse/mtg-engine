use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Sheep creature token.
pub fn token() -> CardDefinition {
    creature("Sheep", &[Color::White], &["Sheep"], 1, 1)
}
