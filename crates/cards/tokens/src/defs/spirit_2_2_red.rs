use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Spirit creature token with menace.
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::Red], &["Spirit"], 2, 2).with_keywords(&[Menace])
}
