use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Human Cleric",
        &[Color::White, Color::Black],
        &["Human", "Cleric"],
        1,
        1,
    )
}
