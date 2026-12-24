use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Insect Warrior",
        &[Color::Black],
        &["Insect", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Flying])
}
