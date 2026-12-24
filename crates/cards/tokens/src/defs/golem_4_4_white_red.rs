use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 4/4 red and white Golem artifact creature token.
pub fn token() -> CardDefinition {
    creature("Golem", &[Color::Red, Color::White], &["Golem"], 4, 4).also_type(CardType::Artifact)
}
