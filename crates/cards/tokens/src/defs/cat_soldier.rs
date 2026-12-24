use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Cat Soldier", &[Color::White], &["Cat", "Soldier"], 1, 1).with_keywords(&[Vigilance])
}
