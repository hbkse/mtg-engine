use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Voja, Friend to Elves: a legendary 3/3 green and white Wolf creature token.
pub fn token() -> CardDefinition {
    creature(
        "Voja, Friend to Elves",
        &[Color::Green, Color::White],
        &["Wolf"],
        3,
        3,
    )
    .legendary()
}
