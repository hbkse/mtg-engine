use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red Soldier creature token.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::Red], &["Soldier"], 1, 1)
}
