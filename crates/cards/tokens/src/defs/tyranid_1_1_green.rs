use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Tyranid creature token.
pub fn token() -> CardDefinition {
    creature("Tyranid", &[Color::Green], &["Tyranid"], 1, 1)
}
