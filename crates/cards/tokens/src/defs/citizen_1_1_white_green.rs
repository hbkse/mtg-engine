use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green and white Citizen creature token.
pub fn token() -> CardDefinition {
    creature("Citizen", &[Color::Green, Color::White], &["Citizen"], 1, 1)
}
