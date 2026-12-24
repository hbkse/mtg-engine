use crate::ids::HOLLOWHENGE_BEAST;
use mtg_engine_core::card::CardDefinition;

// Hollowhenge Beast:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWHENGE_BEAST,
        "Hollowhenge Beast",
        "{3}{G}{G}",
        &["Beast"],
        5,
        5,
    )
}
