use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red, green, and white Sand Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Sand Warrior",
        &[Color::Red, Color::Green, Color::White],
        &["Sand", "Warrior"],
        1,
        1,
    )
}
