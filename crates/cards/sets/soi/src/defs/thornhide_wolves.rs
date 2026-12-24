use crate::ids::THORNHIDE_WOLVES;
use mtg_engine_core::card::CardDefinition;

// Thornhide Wolves: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNHIDE_WOLVES,
        "Thornhide Wolves",
        "{4}{G}",
        &["Wolf"],
        4,
        5,
    )
}
