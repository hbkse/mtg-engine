use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Soldier creature token with lifelink.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::White], &["Soldier"], 1, 1).with_keywords(&[Lifelink])
}
