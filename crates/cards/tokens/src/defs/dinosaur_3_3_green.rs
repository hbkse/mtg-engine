use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Dinosaur creature token.
pub fn token() -> CardDefinition {
    creature("Dinosaur", &[Color::Green], &["Dinosaur"], 3, 3)
}
