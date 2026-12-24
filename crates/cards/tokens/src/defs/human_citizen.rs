use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Human Citizen",
        &[Color::Green, Color::White],
        &["Human", "Citizen"],
        1,
        1,
    )
}
