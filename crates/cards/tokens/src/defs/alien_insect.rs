use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Alien Insect",
        &[Color::Green, Color::White],
        &["Alien", "Insect"],
        1,
        1,
    )
    .with_keywords(&[Flying])
}
