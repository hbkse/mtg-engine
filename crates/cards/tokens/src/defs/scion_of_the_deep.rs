use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Scion of the Deep", &[Color::Blue], &["Octopus"], 8, 8).legendary()
}
