use crate::ids::TEMPEST_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tempest Drake: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPEST_DRAKE,
        "Tempest Drake",
        "{1}{W}{U}",
        &["Drake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
