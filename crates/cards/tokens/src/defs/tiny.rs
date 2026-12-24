use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Tiny, a legendary 2/2 green Dog Detective creature token with trample.
pub fn token() -> CardDefinition {
    creature("Tiny", &[Color::Green], &["Dog", "Detective"], 2, 2)
        .legendary()
        .with_keywords(&[Trample])
}
