use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Merfolk creature token with hexproof.
pub fn token() -> CardDefinition {
    creature("Merfolk", &[Color::Blue], &["Merfolk"], 1, 1).with_keywords(&[Hexproof])
}
