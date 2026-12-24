use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Stangg Twin, a legendary 3/4 red and green Human Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Stangg Twin",
        &[Color::Red, Color::Green],
        &["Human", "Warrior"],
        3,
        4,
    )
    .legendary()
}
