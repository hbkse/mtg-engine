use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 6/6 black Demon creature token with flying.
pub fn token() -> CardDefinition {
    creature("Demon", &[Color::Black], &["Demon"], 6, 6).with_keywords(&[Flying])
}
