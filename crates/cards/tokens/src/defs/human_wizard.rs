use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Human Wizard", &[Color::Blue], &["Human", "Wizard"], 1, 1)
}
