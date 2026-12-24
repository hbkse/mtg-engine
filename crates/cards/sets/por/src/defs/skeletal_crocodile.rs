use crate::ids::SKELETAL_CROCODILE;
use mtg_engine_core::card::CardDefinition;

// Skeletal Crocodile: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETAL_CROCODILE,
        "Skeletal Crocodile",
        "{3}{B}",
        &["Crocodile", "Skeleton"],
        5,
        1,
    )
}
