use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Bird Soldier creature token with flying.
pub fn token() -> CardDefinition {
    creature("Bird Soldier", &[Color::White], &["Bird", "Soldier"], 1, 1).with_keywords(&[Flying])
}
