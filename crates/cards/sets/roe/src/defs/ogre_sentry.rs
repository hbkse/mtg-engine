use crate::ids::OGRE_SENTRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ogre Sentry: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_SENTRY,
        "Ogre Sentry",
        "{1}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Defender])
}
