use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Warrior", &[Color::White], &["Warrior"], 1, 1).with_keywords(&[Vigilance])
}
