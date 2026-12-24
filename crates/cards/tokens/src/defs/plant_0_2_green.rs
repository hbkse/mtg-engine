use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/2 green Plant creature token with defender.
pub fn token() -> CardDefinition {
    creature("Plant", &[Color::Green], &["Plant"], 0, 2).with_keywords(&[Defender])
}
