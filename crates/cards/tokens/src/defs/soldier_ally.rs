use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Soldier Ally creature token.
pub fn token() -> CardDefinition {
    creature("Soldier Ally", &[Color::White], &["Soldier", "Ally"], 1, 1)
}
