use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 red Elemental creature token with trample and haste.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Red], &["Elemental"], 2, 1).with_keywords(&[Trample, Haste])
}
