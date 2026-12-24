use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Leviathan", &[Color::Blue], &["Leviathan"], 8, 8).with_keywords(&[Hexproof])
}
