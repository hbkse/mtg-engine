use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Giant Wizard", &[Color::Blue], &["Giant", "Wizard"], 4, 4)
}
