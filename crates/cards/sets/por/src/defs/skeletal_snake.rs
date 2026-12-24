use crate::ids::SKELETAL_SNAKE;
use mtg_engine_core::card::CardDefinition;

// Skeletal Snake: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETAL_SNAKE,
        "Skeletal Snake",
        "{1}{B}",
        &["Snake", "Skeleton"],
        2,
        1,
    )
}
