use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Merfolk Wizard creature token.
pub fn token() -> CardDefinition {
    creature(
        "Merfolk Wizard",
        &[Color::Blue],
        &["Merfolk", "Wizard"],
        1,
        1,
    )
}
