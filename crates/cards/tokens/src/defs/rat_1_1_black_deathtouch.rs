use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Rat creature token with deathtouch.
pub fn token() -> CardDefinition {
    creature("Rat", &[Color::Black], &["Rat"], 1, 1).with_keywords(&[Keyword::Deathtouch])
}
