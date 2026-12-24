use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 3/3 red Ape Villain creature token with haste".
pub fn token() -> CardDefinition {
    creature("Ape Villain", &[Color::Red], &["Ape", "Villain"], 3, 3).with_keywords(&[Haste])
}
