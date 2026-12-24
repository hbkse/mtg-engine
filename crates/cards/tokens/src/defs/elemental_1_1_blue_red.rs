use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue and red Elemental creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Red, Color::Blue],
        &["Elemental"],
        1,
        1,
    )
}
