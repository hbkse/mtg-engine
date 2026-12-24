use crate::ids::WOODLAND_PATROL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Woodland Patrol: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_PATROL,
        "Woodland Patrol",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
}
