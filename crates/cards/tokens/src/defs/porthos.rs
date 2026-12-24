use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Porthos, a legendary 1/1 green Dog creature token.
pub fn token() -> CardDefinition {
    creature("Porthos", &[Color::Green], &["Dog"], 1, 1).legendary()
}
