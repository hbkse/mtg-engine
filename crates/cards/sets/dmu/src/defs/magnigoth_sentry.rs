use crate::ids::MAGNIGOTH_SENTRY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Magnigoth Sentry: Reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGNIGOTH_SENTRY,
        "Magnigoth Sentry",
        "{3}{G}",
        &["Treefolk"],
        4,
        4,
    )
    .with_keywords(&[Reach])
}
