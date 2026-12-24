use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Centaur creature token.
pub fn token() -> CardDefinition {
    creature("Centaur", &[Color::Green], &["Centaur"], 3, 3)
}
