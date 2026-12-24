use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Vampire creature token.
pub fn token() -> CardDefinition {
    creature("Vampire", &[Color::Black], &["Vampire"], 1, 1)
}
