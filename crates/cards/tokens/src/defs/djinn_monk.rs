use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 blue Djinn Monk creature token with flying.
pub fn token() -> CardDefinition {
    creature("Djinn Monk", &[Color::Blue], &["Djinn", "Monk"], 2, 2).with_keywords(&[Flying])
}
