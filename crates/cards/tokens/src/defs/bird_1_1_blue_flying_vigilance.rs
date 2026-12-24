use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Bird creature token with flying and vigilance.
pub fn token() -> CardDefinition {
    creature("Bird", &[Color::Blue], &["Bird"], 1, 1).with_keywords(&[Flying, Vigilance])
}
