use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Knight creature token with first strike.
pub fn token() -> CardDefinition {
    creature("Knight", &[Color::White], &["Knight"], 2, 2).with_keywords(&[FirstStrike])
}
