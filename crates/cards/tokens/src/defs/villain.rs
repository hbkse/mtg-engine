use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 2/1 black Villain creature token with menace".
pub fn token() -> CardDefinition {
    creature("Villain", &[Color::Black], &["Villain"], 2, 1).with_keywords(&[Menace])
}
