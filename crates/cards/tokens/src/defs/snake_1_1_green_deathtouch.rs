use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Snake", &[Color::Green], &["Snake"], 1, 1).with_keywords(&[Deathtouch])
}
