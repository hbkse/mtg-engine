use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Worm", &[Color::Black, Color::Green], &["Worm"], 1, 1)
}
