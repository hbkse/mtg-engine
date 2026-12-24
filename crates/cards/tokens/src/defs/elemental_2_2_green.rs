use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Elemental creature token.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Green], &["Elemental"], 2, 2)
}
