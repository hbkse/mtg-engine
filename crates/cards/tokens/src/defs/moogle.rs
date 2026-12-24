use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/2 white Moogle creature token with lifelink.
pub fn token() -> CardDefinition {
    creature("Moogle", &[Color::White], &["Moogle"], 1, 2).with_keywords(&[Lifelink])
}
