use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 3/3 colorless Golem artifact creature token with vigilance.
pub fn token() -> CardDefinition {
    creature("Golem", &[], &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Vigilance])
}
