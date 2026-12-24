use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 9/9 blue Kraken creature token.
pub fn token() -> CardDefinition {
    creature("Kraken", &[Color::Blue], &["Kraken"], 9, 9)
}
