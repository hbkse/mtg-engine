use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 black Wraith creature token with menace.
pub fn token() -> CardDefinition {
    creature("Wraith", &[Color::Black], &["Wraith"], 3, 3).with_keywords(&[Menace])
}
