use crate::ids::LONGBOW_ARCHER;
use mtg_engine_core::ability::Keyword::{FirstStrike, Reach};
use mtg_engine_core::card::CardDefinition;

// Longbow Archer: Reach (This creature can block creatures with flying.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONGBOW_ARCHER,
        "Longbow Archer",
        "{W}{W}",
        &["Human", "Soldier", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Reach, FirstStrike])
}
