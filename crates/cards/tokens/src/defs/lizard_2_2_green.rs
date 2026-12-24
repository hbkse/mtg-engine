use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Lizard creature token.
pub fn token() -> CardDefinition {
    creature("Lizard", &[Color::Green], &["Lizard"], 2, 2)
}
