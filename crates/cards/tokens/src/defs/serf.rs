use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 black Serf creature token.
pub fn token() -> CardDefinition {
    creature("Serf", &[Color::Black], &["Serf"], 0, 1)
}
