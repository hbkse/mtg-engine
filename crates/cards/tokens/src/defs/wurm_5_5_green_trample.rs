use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 green Wurm creature token with trample.
pub fn token() -> CardDefinition {
    creature("Wurm", &[Color::Green], &["Wurm"], 5, 5).with_keywords(&[Trample])
}
