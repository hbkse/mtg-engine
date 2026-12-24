use crate::ids::RUBBLE_SLINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Rubble Slinger: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLE_SLINGER,
        "Rubble Slinger",
        "{2}{R/G}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
}
