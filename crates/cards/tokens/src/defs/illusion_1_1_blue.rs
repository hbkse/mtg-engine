use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 1, 1)
}
