use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Guenhwyvar, a legendary 4/1 green Cat creature token with trample.
pub fn token() -> CardDefinition {
    creature("Guenhwyvar", &[Color::Green], &["Cat"], 4, 1)
        .legendary()
        .with_keywords(&[Trample])
}
