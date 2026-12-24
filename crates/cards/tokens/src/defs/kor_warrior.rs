use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Kor Warrior", &[Color::White], &["Kor", "Warrior"], 1, 1)
}
