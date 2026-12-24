use crate::ids::AVEN_SENTRY;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Aven Sentry: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SENTRY,
        "Aven Sentry",
        "{3}{W}",
        &["Bird", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Flying])
}
