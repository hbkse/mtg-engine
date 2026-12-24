use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "First Mate Ragavan",
        &[Color::Red],
        &["Monkey", "Pirate"],
        2,
        1,
    )
    .legendary()
}
