use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/5 green Treefolk Shaman creature token.
pub fn token() -> CardDefinition {
    creature(
        "Treefolk Shaman",
        &[Color::Green],
        &["Treefolk", "Shaman"],
        2,
        5,
    )
}
