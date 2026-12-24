use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 Elemental creature token that's all colors (rule 105.1: white,
/// blue, black, red and green).
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ],
        &["Elemental"],
        2,
        2,
    )
}
