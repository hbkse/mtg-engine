use crate::helpers::*;
use crate::ids::MYSTIC_VISIONARY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Mystic Visionary: Threshold — This creature has flying as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_VISIONARY,
        "Mystic Visionary",
        "{1}{W}",
        &["Human", "Nomad", "Mystic"],
        2,
        1,
    )
    .with_ability(threshold_keyword(Keyword::Flying))
}
