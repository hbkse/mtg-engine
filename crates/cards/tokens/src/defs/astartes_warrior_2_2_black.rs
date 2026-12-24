use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Astartes Warrior creature token with menace.
pub fn token() -> CardDefinition {
    creature(
        "Astartes Warrior",
        &[Color::Black],
        &["Astartes", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Menace])
}
