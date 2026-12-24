use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Frog Lizard creature token.
pub fn token() -> CardDefinition {
    creature("Frog Lizard", &[Color::Green], &["Frog", "Lizard"], 3, 3)
}
