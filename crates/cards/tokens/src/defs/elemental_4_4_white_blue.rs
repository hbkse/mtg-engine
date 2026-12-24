use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 white and blue Elemental creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::White, Color::Blue],
        &["Elemental"],
        4,
        4,
    )
}
