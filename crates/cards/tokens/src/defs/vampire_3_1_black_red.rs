use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Lifelink, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/1 black and red Vampire creature token with trample, lifelink, and haste.
pub fn token() -> CardDefinition {
    creature("Vampire", &[Color::Black, Color::Red], &["Vampire"], 3, 1)
        .with_keywords(&[Trample, Lifelink, Haste])
}
