use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 red Ogre creature token.
pub fn token() -> CardDefinition {
    creature("Ogre", &[Color::Red], &["Ogre"], 3, 3)
}
