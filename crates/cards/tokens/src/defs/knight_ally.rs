use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Knight Ally creature token.
pub fn token() -> CardDefinition {
    creature("Knight Ally", &[Color::White], &["Knight", "Ally"], 2, 2)
}
