use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 green Elemental creature token.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Green], &["Elemental"], 4, 4)
}
