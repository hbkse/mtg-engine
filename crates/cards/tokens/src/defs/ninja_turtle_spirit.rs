use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Ninja Turtle Spirit",
        &[Color::White],
        &["Ninja", "Turtle", "Spirit"],
        1,
        1,
    )
}
