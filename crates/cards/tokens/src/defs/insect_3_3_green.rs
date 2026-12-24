use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Insect creature token.
pub fn token() -> CardDefinition {
    creature("Insect", &[Color::Green], &["Insect"], 3, 3)
}
