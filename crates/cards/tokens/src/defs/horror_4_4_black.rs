use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 black Horror creature token.
pub fn token() -> CardDefinition {
    creature("Horror", &[Color::Black], &["Horror"], 4, 4)
}
