use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 black and red Elemental creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Black, Color::Red],
        &["Elemental"],
        5,
        5,
    )
}
