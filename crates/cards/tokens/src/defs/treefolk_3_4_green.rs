use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Treefolk", &[Color::Green], &["Treefolk"], 3, 4).with_keywords(&[Reach])
}
