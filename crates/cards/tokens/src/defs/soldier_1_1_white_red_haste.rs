use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red and white Soldier creature token with haste.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::Red, Color::White], &["Soldier"], 1, 1).with_keywords(&[Haste])
}
