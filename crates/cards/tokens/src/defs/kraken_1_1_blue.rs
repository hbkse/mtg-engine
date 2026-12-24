use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Kraken creature token with trample.
pub fn token() -> CardDefinition {
    creature("Kraken", &[Color::Blue], &["Kraken"], 1, 1).with_keywords(&[Trample])
}
