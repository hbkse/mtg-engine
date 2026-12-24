use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Illusion Villain",
        &[Color::Blue],
        &["Illusion", "Villain"],
        3,
        3,
    )
}
