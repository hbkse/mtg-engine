use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white and blue Detective creature token.
pub fn token() -> CardDefinition {
    creature(
        "Detective",
        &[Color::White, Color::Blue],
        &["Detective"],
        2,
        2,
    )
}
