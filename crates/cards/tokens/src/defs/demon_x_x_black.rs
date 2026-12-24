use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Demon", &[Color::Black], &["Demon"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Flying])
}
