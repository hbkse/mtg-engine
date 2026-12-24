use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/5 green Spirit creature token.
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::Green], &["Spirit"], 4, 5)
}
