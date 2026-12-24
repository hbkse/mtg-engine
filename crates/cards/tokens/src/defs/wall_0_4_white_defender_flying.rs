use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Defender, Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/4 white Wall creature token with defender and flying.
pub fn token() -> CardDefinition {
    creature("Wall", &[Color::White], &["Wall"], 0, 4).with_keywords(&[Defender, Flying])
}
