use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Faerie Dragon creature token with flying.
pub fn token() -> CardDefinition {
    creature("Faerie Dragon", &[Color::Blue], &["Faerie", "Dragon"], 1, 1).with_keywords(&[Flying])
}
