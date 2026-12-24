use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Horror creature token.
pub fn token() -> CardDefinition {
    creature("Horror", &[Color::Black], &["Horror"], 2, 2)
}
