use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Mowu", &[Color::Green], &["Dog"], 3, 3).legendary()
}
