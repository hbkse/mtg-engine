use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Zombie Druid", &[Color::Black], &["Zombie", "Druid"], 2, 2)
}
