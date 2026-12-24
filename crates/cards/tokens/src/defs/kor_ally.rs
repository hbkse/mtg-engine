use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Kor Ally creature token.
pub fn token() -> CardDefinition {
    creature("Kor Ally", &[Color::White], &["Kor", "Ally"], 1, 1)
}
