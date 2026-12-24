use crate::ids::REARING_EMBERMARE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Rearing Embermare: Reach, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REARING_EMBERMARE,
        "Rearing Embermare",
        "{4}{R}",
        &["Horse", "Beast"],
        4,
        5,
    )
    .with_keywords(&[Reach, Haste])
}
