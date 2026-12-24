use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The token recruit creates (rule 701.70a).
pub fn token() -> CardDefinition {
    creature(
        "Human Soldier",
        &[Color::White],
        &["Human", "Soldier"],
        1,
        1,
    )
}
