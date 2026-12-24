use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Wurm",
        &[Color::Black],
        &["Phyrexian", "Wurm"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Lifelink])
}
