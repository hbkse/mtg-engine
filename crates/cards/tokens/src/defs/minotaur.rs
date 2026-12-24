use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/3 red Minotaur creature token.
pub fn token() -> CardDefinition {
    creature("Minotaur", &[Color::Red], &["Minotaur"], 2, 3)
}
