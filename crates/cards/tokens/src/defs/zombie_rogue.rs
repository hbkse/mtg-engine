use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 blue and black Zombie Rogue creature token.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Rogue",
        &[Color::Blue, Color::Black],
        &["Zombie", "Rogue"],
        2,
        2,
    )
}
