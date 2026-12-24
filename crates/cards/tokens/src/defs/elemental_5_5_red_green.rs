use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 red and green Elemental creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Red, Color::Green],
        &["Elemental"],
        5,
        5,
    )
}
