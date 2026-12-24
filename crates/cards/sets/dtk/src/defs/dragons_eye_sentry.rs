use crate::ids::DRAGONS_EYE_SENTRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dragon's Eye Sentry: Defender, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONS_EYE_SENTRY,
        "Dragon's Eye Sentry",
        "{W}",
        &["Human", "Monk"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::FirstStrike])
}
