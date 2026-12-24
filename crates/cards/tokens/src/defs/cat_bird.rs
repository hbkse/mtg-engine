use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Cat Bird creature token with flying.
pub fn token() -> CardDefinition {
    creature("Cat Bird", &[Color::White], &["Cat", "Bird"], 1, 1).with_keywords(&[Flying])
}
