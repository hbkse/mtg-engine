use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red Survivor creature token.
pub fn token() -> CardDefinition {
    creature("Survivor", &[Color::Red], &["Survivor"], 1, 1)
}
