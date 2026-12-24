use crate::ids::SKYRAKER_GIANT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Skyraker Giant: Reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYRAKER_GIANT,
        "Skyraker Giant",
        "{2}{R}{R}",
        &["Giant"],
        4,
        3,
    )
    .with_keywords(&[Reach])
}
