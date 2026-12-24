use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green and blue Drake creature token with flying.
pub fn token() -> CardDefinition {
    creature("Drake", &[Color::Blue, Color::Green], &["Drake"], 2, 2).with_keywords(&[Flying])
}
