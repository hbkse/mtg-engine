use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Human Warrior",
        &[Color::Red, Color::White],
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Trample, Haste])
}
