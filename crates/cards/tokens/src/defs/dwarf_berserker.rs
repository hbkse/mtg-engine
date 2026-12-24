use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Dwarf Berserker",
        &[Color::Red],
        &["Dwarf", "Berserker"],
        2,
        1,
    )
}
