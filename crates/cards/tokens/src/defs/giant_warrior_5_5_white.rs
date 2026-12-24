use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 white Giant Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Giant Warrior",
        &[Color::White],
        &["Giant", "Warrior"],
        5,
        5,
    )
}
