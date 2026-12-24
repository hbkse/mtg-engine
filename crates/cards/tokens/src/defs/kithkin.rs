use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Kithkin", &[Color::Green, Color::White], &["Kithkin"], 1, 1)
}
