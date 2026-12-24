use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

pub fn token() -> CardDefinition {
    super::cat_1_1_white::token().with_keywords(&[Lifelink])
}
