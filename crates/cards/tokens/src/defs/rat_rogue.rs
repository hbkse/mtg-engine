use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Rat Rogue creature token.
pub fn token() -> CardDefinition {
    creature("Rat Rogue", &[Color::Black], &["Rat", "Rogue"], 1, 1)
}
