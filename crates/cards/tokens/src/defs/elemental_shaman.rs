use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/1 red Elemental Shaman creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elemental Shaman",
        &[Color::Red],
        &["Elemental", "Shaman"],
        3,
        1,
    )
}
