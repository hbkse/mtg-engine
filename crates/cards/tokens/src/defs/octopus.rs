use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An 8/8 blue Octopus creature token.
pub fn token() -> CardDefinition {
    creature("Octopus", &[Color::Blue], &["Octopus"], 8, 8)
}
