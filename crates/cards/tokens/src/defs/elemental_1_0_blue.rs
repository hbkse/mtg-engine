use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/0 blue Elemental creature token.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Blue], &["Elemental"], 1, 0)
}
