use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Demon Berserker",
        &[Color::Red],
        &["Demon", "Berserker"],
        2,
        3,
    )
    .with_keywords(&[Menace])
}
