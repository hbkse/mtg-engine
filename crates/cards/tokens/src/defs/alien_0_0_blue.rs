use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/0 blue Alien creature token.
pub fn token() -> CardDefinition {
    creature("Alien", &[Color::Blue], &["Alien"], 0, 0)
}
