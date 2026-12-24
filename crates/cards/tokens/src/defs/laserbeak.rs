use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Hexproof};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Laserbeak", &[Color::Blue], &["Robot"], 2, 2)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Flying, Hexproof])
}
