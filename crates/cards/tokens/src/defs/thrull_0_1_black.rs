use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 black Thrull creature token.
pub fn token() -> CardDefinition {
    creature("Thrull", &[Color::Black], &["Thrull"], 0, 1)
}
