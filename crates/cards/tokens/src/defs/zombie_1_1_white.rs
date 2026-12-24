use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 1/1 white Zombie creature token".
pub fn token() -> CardDefinition {
    creature("Zombie", &[Color::White], &["Zombie"], 1, 1)
}
