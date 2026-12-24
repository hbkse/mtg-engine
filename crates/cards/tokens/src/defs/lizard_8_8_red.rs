use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An 8/8 red Lizard creature token.
pub fn token() -> CardDefinition {
    creature("Lizard", &[Color::Red], &["Lizard"], 8, 8)
}
