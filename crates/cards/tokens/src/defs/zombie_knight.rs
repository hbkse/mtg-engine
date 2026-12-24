use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Zombie Knight creature token with menace.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Knight",
        &[Color::Black],
        &["Zombie", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Menace])
}
