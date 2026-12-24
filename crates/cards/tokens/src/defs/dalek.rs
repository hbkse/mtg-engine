use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Dalek", &[Color::Black], &["Dalek"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Menace])
}
