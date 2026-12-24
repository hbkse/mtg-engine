use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/0 green Ooze creature token with trample.
pub fn token() -> CardDefinition {
    creature("Ooze", &[Color::Green], &["Ooze"], 0, 0).with_keywords(&[Trample])
}
