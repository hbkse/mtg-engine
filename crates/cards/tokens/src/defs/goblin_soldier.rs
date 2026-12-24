use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red and white Goblin Soldier creature token.
pub fn token() -> CardDefinition {
    creature(
        "Goblin Soldier",
        &[Color::Red, Color::White],
        &["Goblin", "Soldier"],
        1,
        1,
    )
}
