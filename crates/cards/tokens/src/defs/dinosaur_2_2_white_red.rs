use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Dinosaur", &[Color::White, Color::Red], &["Dinosaur"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
