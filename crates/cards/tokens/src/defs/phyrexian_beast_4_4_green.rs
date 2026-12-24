use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 green Phyrexian Beast creature token.
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Beast",
        &[Color::Green],
        &["Phyrexian", "Beast"],
        4,
        4,
    )
}
