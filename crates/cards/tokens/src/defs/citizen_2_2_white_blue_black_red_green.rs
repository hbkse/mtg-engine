use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 Citizen creature token that's all colors.
pub fn token() -> CardDefinition {
    creature(
        "Citizen",
        &[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ],
        &["Citizen"],
        2,
        2,
    )
}
