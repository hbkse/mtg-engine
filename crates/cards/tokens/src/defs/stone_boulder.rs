use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 3/1 colorless Wall artifact creature token with defender named Stone
/// Boulder".
pub fn token() -> CardDefinition {
    creature("Stone Boulder", &[], &["Wall"], 3, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
}
