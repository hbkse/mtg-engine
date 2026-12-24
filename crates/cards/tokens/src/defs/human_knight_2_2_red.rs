use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Human Knight creature token with trample and haste.
pub fn token() -> CardDefinition {
    creature("Human Knight", &[Color::Red], &["Human", "Knight"], 2, 2)
        .with_keywords(&[Trample, Haste])
}
