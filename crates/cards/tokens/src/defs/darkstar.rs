use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Darkstar", &[Color::White, Color::Black], &["Dog"], 2, 2).legendary()
}
