use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 2/1 blue Phyrexian Myr artifact creature token.
pub fn token() -> CardDefinition {
    creature("Phyrexian Myr", &[Color::Blue], &["Phyrexian", "Myr"], 2, 1)
        .also_type(CardType::Artifact)
}
