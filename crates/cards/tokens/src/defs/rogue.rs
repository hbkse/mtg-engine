use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Rogue creature token.
pub fn token() -> CardDefinition {
    creature("Rogue", &[Color::Black], &["Rogue"], 2, 2)
}
