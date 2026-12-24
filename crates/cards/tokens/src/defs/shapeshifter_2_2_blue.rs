use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Changeling;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Shapeshifter", &[Color::Blue], &["Shapeshifter"], 2, 2).with_keywords(&[Changeling])
}
