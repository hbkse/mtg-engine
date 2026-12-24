use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/3 blue Salamander Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Salamander Warrior",
        &[Color::Blue],
        &["Salamander", "Warrior"],
        4,
        3,
    )
}
