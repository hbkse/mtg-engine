use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Cherubael", &[Color::Black], &["Demon"], 4, 4)
        .legendary()
        .with_keywords(&[Flying])
}
