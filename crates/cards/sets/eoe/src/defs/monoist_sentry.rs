use crate::ids::MONOIST_SENTRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Monoist Sentry: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONOIST_SENTRY, "Monoist Sentry", "{B}", &["Robot"], 4, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
}
