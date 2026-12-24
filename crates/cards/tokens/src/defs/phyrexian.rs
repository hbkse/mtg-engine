use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Phyrexian creature token.
pub fn token() -> CardDefinition {
    creature("Phyrexian", &[Color::Black], &["Phyrexian"], 2, 2)
}
