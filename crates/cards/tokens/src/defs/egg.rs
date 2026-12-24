use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 green Egg creature token with defender.
pub fn token() -> CardDefinition {
    creature("Egg", &[Color::Green], &["Egg"], 0, 1).with_keywords(&[Keyword::Defender])
}
