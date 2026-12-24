use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Changeling;
use mtg_engine_core::card::CardDefinition;

pub fn token() -> CardDefinition {
    creature("Shapeshifter", &[], &["Shapeshifter"], 1, 1).with_keywords(&[Changeling])
}
