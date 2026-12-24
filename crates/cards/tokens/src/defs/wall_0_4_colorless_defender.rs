use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;

/// "A 0/4 colorless Wall creature token with defender".
pub fn token() -> CardDefinition {
    creature("Wall", &[], &["Wall"], 0, 4).with_keywords(&[Defender])
}
