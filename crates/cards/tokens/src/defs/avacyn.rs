use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Indestructible, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Avacyn, a legendary 8/8 white Angel creature token with flying,
/// vigilance, and indestructible.
pub fn token() -> CardDefinition {
    creature("Avacyn", &[Color::White], &["Angel"], 8, 8)
        .legendary()
        .with_keywords(&[Flying, Vigilance, Indestructible])
}
