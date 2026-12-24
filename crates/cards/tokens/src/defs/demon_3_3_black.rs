use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 black Demon creature token.
pub fn token() -> CardDefinition {
    creature("Demon", &[Color::Black], &["Demon"], 3, 3)
}
