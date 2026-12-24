use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 0/1 blue Homunculus artifact creature token.
pub fn token() -> CardDefinition {
    creature("Homunculus", &[Color::Blue], &["Homunculus"], 0, 1).also_type(CardType::Artifact)
}
