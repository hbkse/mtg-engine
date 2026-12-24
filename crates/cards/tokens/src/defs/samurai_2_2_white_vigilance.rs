use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Samurai creature token with vigilance.
pub fn token() -> CardDefinition {
    creature("Samurai", &[Color::White], &["Samurai"], 2, 2).with_keywords(&[Vigilance])
}
