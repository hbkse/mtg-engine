use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/3 blue Crab creature token.
pub fn token() -> CardDefinition {
    creature("Crab", &[Color::Blue], &["Crab"], 0, 3)
}
