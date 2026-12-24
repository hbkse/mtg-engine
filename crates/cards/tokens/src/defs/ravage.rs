use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Deathtouch, Menace};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Ravage", &[Color::Black], &["Robot"], 3, 3)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Menace, Deathtouch])
}
