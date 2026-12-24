use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/2 blue Reflection creature token.
pub fn token() -> CardDefinition {
    creature("Reflection", &[Color::Blue], &["Reflection"], 3, 2)
}
