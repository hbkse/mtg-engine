use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Beast", &[Color::Green], &["Beast"], 5, 5).with_keywords(&[Trample])
}
