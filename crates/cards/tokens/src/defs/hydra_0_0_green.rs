use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/0 green Hydra creature token.
pub fn token() -> CardDefinition {
    creature("Hydra", &[Color::Green], &["Hydra"], 0, 0)
}
