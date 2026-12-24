use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;

pub fn token() -> CardDefinition {
    super::beast_4_4_green::token().with_keywords(&[Trample])
}
