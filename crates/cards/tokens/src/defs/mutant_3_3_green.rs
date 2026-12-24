use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Mutant", &[Color::Green], &["Mutant"], 3, 3).with_keywords(&[Deathtouch])
}
