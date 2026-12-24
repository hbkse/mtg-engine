use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Wurm",
        &[Color::Black],
        &["Phyrexian", "Wurm"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Deathtouch])
}
