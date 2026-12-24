use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Warrior creature token.
pub fn token() -> CardDefinition {
    creature("Warrior", &[Color::White], &["Warrior"], 1, 1)
}
