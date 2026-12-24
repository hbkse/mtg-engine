use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red and green Beast creature token with trample.
pub fn token() -> CardDefinition {
    creature("Beast", &[Color::Red, Color::Green], &["Beast"], 4, 4).with_keywords(&[Trample])
}
