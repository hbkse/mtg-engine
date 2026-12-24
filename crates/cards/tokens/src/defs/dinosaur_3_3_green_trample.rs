use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Dinosaur creature token with trample.
pub fn token() -> CardDefinition {
    creature("Dinosaur", &[Color::Green], &["Dinosaur"], 3, 3).with_keywords(&[Trample])
}
