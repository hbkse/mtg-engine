use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Skeleton Pirate creature token.
pub fn token() -> CardDefinition {
    creature(
        "Skeleton Pirate",
        &[Color::Black],
        &["Skeleton", "Pirate"],
        2,
        2,
    )
}
