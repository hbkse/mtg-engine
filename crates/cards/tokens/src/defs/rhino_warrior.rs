use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 green Rhino Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Rhino Warrior",
        &[Color::Green],
        &["Rhino", "Warrior"],
        4,
        4,
    )
}
