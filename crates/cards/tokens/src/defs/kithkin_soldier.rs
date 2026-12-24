use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 white Kithkin Soldier creature token.
pub fn token() -> CardDefinition {
    creature(
        "Kithkin Soldier",
        &[Color::White],
        &["Kithkin", "Soldier"],
        1,
        1,
    )
}
