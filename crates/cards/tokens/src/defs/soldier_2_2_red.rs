use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Soldier creature token.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::Red], &["Soldier"], 2, 2)
}
