use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Pegasus creature token with flying.
pub fn token() -> CardDefinition {
    creature("Pegasus", &[Color::White], &["Pegasus"], 1, 1).with_keywords(&[Flying])
}
