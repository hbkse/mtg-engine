use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/4 black Spider creature token with reach.
pub fn token() -> CardDefinition {
    creature("Spider", &[Color::Black], &["Spider"], 2, 4).with_keywords(&[Reach])
}
