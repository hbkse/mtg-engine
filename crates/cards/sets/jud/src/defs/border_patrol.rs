use crate::ids::BORDER_PATROL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Border Patrol: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORDER_PATROL,
        "Border Patrol",
        "{4}{W}",
        &["Human", "Nomad"],
        1,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
}
