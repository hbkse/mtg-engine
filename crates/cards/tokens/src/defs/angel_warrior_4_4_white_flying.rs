use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Angel Warrior",
        &[Color::White],
        &["Angel", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Flying])
}
