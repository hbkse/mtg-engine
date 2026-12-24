use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Karox Bladewing, a legendary 4/4 red Dragon creature token with flying.
pub fn token() -> CardDefinition {
    creature("Karox Bladewing", &[Color::Red], &["Dragon"], 4, 4)
        .legendary()
        .with_keywords(&[Flying])
}
