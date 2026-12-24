use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/1 black Skeleton creature token with menace.
pub fn token() -> CardDefinition {
    creature("Skeleton", &[Color::Black], &["Skeleton"], 4, 1).with_keywords(&[Keyword::Menace])
}
