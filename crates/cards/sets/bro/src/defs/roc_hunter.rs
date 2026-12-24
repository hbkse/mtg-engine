use crate::ids::ROC_HUNTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Roc Hunter: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROC_HUNTER,
        "Roc Hunter",
        "{1}{R}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Reach])
}
