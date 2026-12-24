use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Goblin", &[Color::Black, Color::Red], &["Goblin"], 1, 1)
}
