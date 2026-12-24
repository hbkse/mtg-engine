use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/2 green Plant Warrior creature token with reach.
pub fn token() -> CardDefinition {
    creature(
        "Plant Warrior",
        &[Color::Green],
        &["Plant", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Reach])
}
