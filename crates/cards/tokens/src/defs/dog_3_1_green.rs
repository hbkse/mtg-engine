use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/1 green Dog creature token with vigilance.
pub fn token() -> CardDefinition {
    creature("Dog", &[Color::Green], &["Dog"], 3, 1).with_keywords(&[Vigilance])
}
