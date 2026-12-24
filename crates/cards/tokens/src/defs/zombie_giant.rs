use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 black Zombie Giant creature token.
pub fn token() -> CardDefinition {
    creature("Zombie Giant", &[Color::Black], &["Zombie", "Giant"], 5, 5)
}
