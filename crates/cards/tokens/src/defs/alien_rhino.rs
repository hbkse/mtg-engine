use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Alien Rhino", &[Color::White], &["Alien", "Rhino"], 4, 4)
}
