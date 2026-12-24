use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 6/1 green Insect creature token with shroud.
pub fn token() -> CardDefinition {
    creature("Insect", &[Color::Green], &["Insect"], 6, 1).with_keywords(&[Keyword::Shroud])
}
