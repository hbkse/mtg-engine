use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 6/6 green Wurm creature token.
pub fn token() -> CardDefinition {
    creature("Wurm", &[Color::Green], &["Wurm"], 6, 6)
}
