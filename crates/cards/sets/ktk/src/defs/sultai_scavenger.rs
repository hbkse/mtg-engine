use crate::ids::SULTAI_SCAVENGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Sultai Scavenger: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULTAI_SCAVENGER,
        "Sultai Scavenger",
        "{5}{B}",
        &["Bird", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Delve, Flying])
}
