use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/3 black Ogre Warrior creature token.
pub fn token() -> CardDefinition {
    creature("Ogre Warrior", &[Color::Black], &["Ogre", "Warrior"], 4, 3)
}
