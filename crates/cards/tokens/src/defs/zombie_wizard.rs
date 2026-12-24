use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue and black Zombie Wizard creature token.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Wizard",
        &[Color::Blue, Color::Black],
        &["Zombie", "Wizard"],
        1,
        1,
    )
}
