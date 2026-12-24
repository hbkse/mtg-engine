use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/1 red Beast creature token named Carnivore.
pub fn token() -> CardDefinition {
    creature("Carnivore", &[Color::Red], &["Beast"], 3, 1)
}
