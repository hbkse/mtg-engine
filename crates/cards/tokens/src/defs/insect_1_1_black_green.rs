use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black and green Insect creature token.
pub fn token() -> CardDefinition {
    creature("Insect", &[Color::Black, Color::Green], &["Insect"], 1, 1)
}
