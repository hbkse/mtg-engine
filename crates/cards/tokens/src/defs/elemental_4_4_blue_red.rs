use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Blue, Color::Red],
        &["Elemental"],
        4,
        4,
    )
}
