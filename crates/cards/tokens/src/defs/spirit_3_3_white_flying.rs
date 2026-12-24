use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 white Spirit creature token with flying.
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::White], &["Spirit"], 3, 3).with_keywords(&[Keyword::Flying])
}
