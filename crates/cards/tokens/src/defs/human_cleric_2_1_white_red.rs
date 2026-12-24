use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Human Cleric",
        &[Color::Red, Color::White],
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Lifelink, Haste])
}
