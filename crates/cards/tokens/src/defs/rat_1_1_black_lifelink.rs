use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

/// A 1/1 black Rat creature token with lifelink.
pub fn token() -> CardDefinition {
    super::rat_1_1_black::token().with_keywords(&[Lifelink])
}
