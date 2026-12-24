use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 6/6 black Wurm creature token with trample.
pub fn token() -> CardDefinition {
    creature("Wurm", &[Color::Black], &["Wurm"], 6, 6).with_keywords(&[Trample])
}
