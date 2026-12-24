use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Romulan creature token.
pub fn token() -> CardDefinition {
    creature("Romulan", &[Color::Black], &["Romulan"], 2, 2)
}
