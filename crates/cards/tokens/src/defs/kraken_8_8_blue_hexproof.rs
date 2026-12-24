use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An 8/8 blue Kraken creature token with hexproof.
pub fn token() -> CardDefinition {
    creature("Kraken", &[Color::Blue], &["Kraken"], 8, 8).with_keywords(&[Hexproof])
}
