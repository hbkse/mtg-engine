use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Frog creature token.
pub fn token() -> CardDefinition {
    creature("Frog", &[Color::Green], &["Frog"], 1, 1)
}
