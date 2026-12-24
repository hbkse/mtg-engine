use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Deathtouch, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Assassin", &[Color::Black], &["Assassin"], 1, 1).with_keywords(&[Deathtouch, Haste])
}
