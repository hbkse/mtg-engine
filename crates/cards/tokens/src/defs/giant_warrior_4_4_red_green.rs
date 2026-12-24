use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red and green Giant Warrior creature token with haste.
pub fn token() -> CardDefinition {
    creature(
        "Giant Warrior",
        &[Color::Red, Color::Green],
        &["Giant", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Haste])
}
