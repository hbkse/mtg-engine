use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 green Varmint creature token.
pub fn token() -> CardDefinition {
    creature("Varmint", &[Color::Green], &["Varmint"], 2, 1)
}
