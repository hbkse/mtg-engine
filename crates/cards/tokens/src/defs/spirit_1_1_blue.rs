use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Spirit creature token with flying.
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::Blue], &["Spirit"], 1, 1).with_keywords(&[Flying])
}
