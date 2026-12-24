use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red Giant creature token.
pub fn token() -> CardDefinition {
    creature("Giant", &[Color::Red], &["Giant"], 4, 4)
}
