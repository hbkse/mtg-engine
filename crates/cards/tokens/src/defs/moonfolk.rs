use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/2 blue Moonfolk creature token with flying.
pub fn token() -> CardDefinition {
    creature("Moonfolk", &[Color::Blue], &["Moonfolk"], 1, 2).with_keywords(&[Flying])
}
