use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 blue Sphinx creature token with flying.
pub fn token() -> CardDefinition {
    creature("Sphinx", &[Color::Blue], &["Sphinx"], 4, 4).with_keywords(&[Flying])
}
