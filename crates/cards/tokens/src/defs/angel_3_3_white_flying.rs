use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 white Angel creature token with flying.
pub fn token() -> CardDefinition {
    creature("Angel", &[Color::White], &["Angel"], 3, 3).with_keywords(&[Flying])
}
