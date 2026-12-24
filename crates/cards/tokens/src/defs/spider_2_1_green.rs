use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Spider", &[Color::Green], &["Spider"], 2, 1).with_keywords(&[Reach])
}
