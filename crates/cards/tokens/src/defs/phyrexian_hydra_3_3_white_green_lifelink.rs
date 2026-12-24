use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Hydra",
        &[Color::Green, Color::White],
        &["Phyrexian", "Hydra"],
        3,
        3,
    )
    .with_keywords(&[Lifelink])
}
