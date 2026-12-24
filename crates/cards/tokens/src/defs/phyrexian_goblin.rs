use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Goblin",
        &[Color::Red],
        &["Phyrexian", "Goblin"],
        1,
        1,
    )
}
