use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Saproling creature token.
pub fn token() -> CardDefinition {
    creature("Saproling", &[Color::Green], &["Saproling"], 1, 1)
}
