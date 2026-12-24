use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/3 white Wall creature token with defender.
pub fn token() -> CardDefinition {
    creature("Wall", &[Color::White], &["Wall"], 0, 3).with_keywords(&[Defender])
}
