use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 white Insect creature token with flying.
pub fn token() -> CardDefinition {
    creature("Insect", &[Color::White], &["Insect"], 2, 1).with_keywords(&[Flying])
}
