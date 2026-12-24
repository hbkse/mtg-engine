use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 white Cat Warrior creature token.
pub fn token() -> CardDefinition {
    creature("Cat Warrior", &[Color::White], &["Cat", "Warrior"], 2, 1)
}
