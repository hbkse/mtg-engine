use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Tentacle creature token.
pub fn token() -> CardDefinition {
    creature("Tentacle", &[Color::Blue], &["Tentacle"], 1, 1)
}
