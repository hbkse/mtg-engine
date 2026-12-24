use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Boo, a legendary 1/1 red Hamster creature token with trample and haste.
pub fn token() -> CardDefinition {
    creature("Boo", &[Color::Red], &["Hamster"], 1, 1)
        .legendary()
        .with_keywords(&[Trample, Haste])
}
