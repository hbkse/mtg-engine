use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 red Dragon Spirit creature token with flying.
pub fn token() -> CardDefinition {
    creature("Dragon Spirit", &[Color::Red], &["Dragon", "Spirit"], 5, 5).with_keywords(&[Flying])
}
