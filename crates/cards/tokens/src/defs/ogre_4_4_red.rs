use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red Ogre creature token.
pub fn token() -> CardDefinition {
    creature("Ogre", &[Color::Red], &["Ogre"], 4, 4)
}
