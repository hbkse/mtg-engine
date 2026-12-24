use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 green Wurm creature token.
pub fn token() -> CardDefinition {
    creature("Wurm", &[Color::Green], &["Wurm"], 4, 4)
}
