use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 1/1 white Clown Robot artifact creature token.
pub fn token() -> CardDefinition {
    creature("Clown Robot", &[Color::White], &["Clown", "Robot"], 1, 1)
        .also_type(CardType::Artifact)
}
