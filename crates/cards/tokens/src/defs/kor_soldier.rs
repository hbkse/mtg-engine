use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Kor Soldier creature token.
pub fn token() -> CardDefinition {
    creature("Kor Soldier", &[Color::White], &["Kor", "Soldier"], 1, 1)
}
