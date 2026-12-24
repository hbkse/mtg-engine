use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Vampire Knight",
        &[Color::Black],
        &["Vampire", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
}
