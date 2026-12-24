use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 white Angel creature token with flying and vigilance.
pub fn token() -> CardDefinition {
    creature("Angel", &[Color::White], &["Angel"], 4, 4).with_keywords(&[Flying, Vigilance])
}
