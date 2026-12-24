use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 4/4 white and blue Golem artifact creature token.
pub fn token() -> CardDefinition {
    creature("Golem", &[Color::White, Color::Blue], &["Golem"], 4, 4).also_type(CardType::Artifact)
}
