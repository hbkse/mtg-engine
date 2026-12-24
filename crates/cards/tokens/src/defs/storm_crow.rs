use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/2 blue Bird creature token with flying named Storm Crow.
pub fn token() -> CardDefinition {
    creature("Storm Crow", &[Color::Blue], &["Bird"], 1, 2).with_keywords(&[Flying])
}
