use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An 8/8 red, green and white Beast creature token.
pub fn token() -> CardDefinition {
    creature(
        "Beast",
        &[Color::Red, Color::Green, Color::White],
        &["Beast"],
        8,
        8,
    )
}
