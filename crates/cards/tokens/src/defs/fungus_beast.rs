use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Fungus Beast", &[Color::Green], &["Fungus", "Beast"], 4, 4).with_keywords(&[Trample])
}
