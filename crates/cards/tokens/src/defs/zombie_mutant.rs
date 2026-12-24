use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Zombie Mutant creature token.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Mutant",
        &[Color::Black],
        &["Zombie", "Mutant"],
        2,
        2,
    )
}
