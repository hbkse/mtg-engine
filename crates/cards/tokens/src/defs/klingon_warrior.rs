use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 red Klingon Warrior creature token with haste.
pub fn token() -> CardDefinition {
    creature(
        "Klingon Warrior",
        &[Color::Red],
        &["Klingon", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Haste])
}
