use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Alien Warrior creature token.
pub fn token() -> CardDefinition {
    creature("Alien Warrior", &[Color::Red], &["Alien", "Warrior"], 2, 2)
}
