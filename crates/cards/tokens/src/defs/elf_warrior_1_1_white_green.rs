use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green and white Elf Warrior creature token.
pub fn token() -> CardDefinition {
    creature(
        "Elf Warrior",
        &[Color::Green, Color::White],
        &["Elf", "Warrior"],
        1,
        1,
    )
}
