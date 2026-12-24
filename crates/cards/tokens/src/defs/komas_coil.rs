use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Koma's Coil", &[Color::Blue], &["Serpent"], 3, 3)
}
