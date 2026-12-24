use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Insect creature token with flying and deathtouch.
pub fn token() -> CardDefinition {
    creature("Insect", &[Color::Green], &["Insect"], 1, 1).with_keywords(&[Flying, Deathtouch])
}
