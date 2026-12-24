use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Harpy creature token with flying.
pub fn token() -> CardDefinition {
    creature("Harpy", &[Color::Black], &["Harpy"], 1, 1).with_keywords(&[Keyword::Flying])
}
