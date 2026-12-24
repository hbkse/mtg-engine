use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 3/3 green Elephant creature token".
pub fn token() -> CardDefinition {
    creature("Elephant", &[Color::Green], &["Elephant"], 3, 3)
}
