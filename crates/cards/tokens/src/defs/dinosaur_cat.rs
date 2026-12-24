use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red and white Dinosaur Cat creature token.
pub fn token() -> CardDefinition {
    creature(
        "Dinosaur Cat",
        &[Color::Red, Color::White],
        &["Dinosaur", "Cat"],
        2,
        2,
    )
}
