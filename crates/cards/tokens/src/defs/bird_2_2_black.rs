use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Bird creature token with flying.
pub fn token() -> CardDefinition {
    creature("Bird", &[Color::Black], &["Bird"], 2, 2).with_keywords(&[Flying])
}
