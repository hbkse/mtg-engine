use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Griffin creature token with flying.
pub fn token() -> CardDefinition {
    creature("Griffin", &[Color::White], &["Griffin"], 2, 2).with_keywords(&[Flying])
}
