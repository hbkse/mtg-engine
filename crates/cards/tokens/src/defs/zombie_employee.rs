use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Zombie Employee creature token.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Employee",
        &[Color::Black],
        &["Zombie", "Employee"],
        2,
        2,
    )
}
