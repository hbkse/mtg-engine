use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Ooze creature token.
pub fn token() -> CardDefinition {
    creature("Ooze", &[Color::Green], &["Ooze"], 2, 2)
}
