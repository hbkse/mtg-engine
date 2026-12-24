use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red Hamster creature token.
pub fn token() -> CardDefinition {
    creature("Hamster", &[Color::Red], &["Hamster"], 1, 1)
}
