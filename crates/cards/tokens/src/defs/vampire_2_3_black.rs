use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Vampire", &[Color::Black], &["Vampire"], 2, 3).with_keywords(&[Flying, Lifelink])
}
