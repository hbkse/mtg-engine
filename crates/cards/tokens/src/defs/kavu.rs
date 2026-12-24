use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 Kavu creature token with trample that's all colors.
pub fn token() -> CardDefinition {
    creature(
        "Kavu",
        &[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ],
        &["Kavu"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
