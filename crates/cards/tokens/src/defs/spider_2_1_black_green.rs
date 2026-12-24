use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Menace, Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/1 black and green Spider creature token with menace and reach.
pub fn token() -> CardDefinition {
    creature("Spider", &[Color::Black, Color::Green], &["Spider"], 2, 1)
        .with_keywords(&[Menace, Reach])
}
