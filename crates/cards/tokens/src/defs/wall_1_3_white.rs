use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/3 white Wall creature token with defender.
pub fn token() -> CardDefinition {
    creature("Wall", &[Color::White], &["Wall"], 1, 3).with_keywords(&[Defender])
}
