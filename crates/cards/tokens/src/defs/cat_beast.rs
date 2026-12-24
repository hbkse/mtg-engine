use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Cat Beast", &[Color::White], &["Cat", "Beast"], 2, 2)
}
