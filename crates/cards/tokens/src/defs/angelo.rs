use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Angelo, a legendary 1/1 green and white Dog creature token.
pub fn token() -> CardDefinition {
    creature("Angelo", &[Color::Green, Color::White], &["Dog"], 1, 1).legendary()
}
