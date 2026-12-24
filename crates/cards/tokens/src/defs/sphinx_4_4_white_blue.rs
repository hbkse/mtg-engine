use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 white and blue Sphinx creature token with flying and vigilance.
pub fn token() -> CardDefinition {
    creature("Sphinx", &[Color::White, Color::Blue], &["Sphinx"], 4, 4)
        .with_keywords(&[Flying, Vigilance])
}
