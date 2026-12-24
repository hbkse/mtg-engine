use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Fractal", &[Color::Green, Color::Blue], &["Fractal"], 0, 0)
}
