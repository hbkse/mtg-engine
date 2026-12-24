use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Rebel creature token.
pub fn token() -> CardDefinition {
    creature("Rebel", &[Color::Red], &["Rebel"], 2, 2)
}
