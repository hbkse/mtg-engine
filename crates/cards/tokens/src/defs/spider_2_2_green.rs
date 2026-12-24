use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Spider creature token with reach.
pub fn token() -> CardDefinition {
    creature("Spider", &[Color::Green], &["Spider"], 2, 2).with_keywords(&[Reach])
}
