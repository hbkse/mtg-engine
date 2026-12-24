use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 blue Illusion creature token.
pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 2, 2)
}
