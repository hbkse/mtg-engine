use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Mindless-One", &[Color::Black], &["Mindless-One"], 3, 1)
}
