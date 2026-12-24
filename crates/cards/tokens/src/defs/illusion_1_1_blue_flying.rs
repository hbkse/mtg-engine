use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Illusion creature token with flying.
pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 1, 1).with_keywords(&[Keyword::Flying])
}
