use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Inkling", &[Color::White, Color::Black], &["Inkling"], 2, 1).with_keywords(&[Flying])
}
