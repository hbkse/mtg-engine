use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 black Warrior creature token.
pub fn token() -> CardDefinition {
    creature("Warrior", &[Color::Black], &["Warrior"], 2, 1)
}
