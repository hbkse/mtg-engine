use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Elf Warrior", &[Color::Green], &["Elf", "Warrior"], 1, 1)
}
