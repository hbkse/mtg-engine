use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Merfolk", &[Color::White, Color::Blue], &["Merfolk"], 1, 1)
}
