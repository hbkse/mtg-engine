use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 white Astartes Warrior creature token with vigilance.
pub fn token() -> CardDefinition {
    creature(
        "Astartes Warrior",
        &[Color::White],
        &["Astartes", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
