use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 black Beast creature token with deathtouch.
pub fn token() -> CardDefinition {
    creature("Beast", &[Color::Black], &["Beast"], 3, 3).with_keywords(&[Deathtouch])
}
