use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Insect", &[Color::Blue, Color::Red], &["Insect"], 1, 1)
        .with_keywords(&[Flying, Haste])
}
