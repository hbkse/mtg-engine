use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red and green Goblin Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Goblin Warrior",
        &[Color::Red, Color::Green],
        &["Goblin", "Warrior"],
        1,
        1,
    )
}
