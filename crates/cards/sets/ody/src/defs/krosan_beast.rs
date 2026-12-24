use crate::helpers::*;
use crate::ids::KROSAN_BEAST;
use mtg_engine_core::card::CardDefinition;

// Krosan Beast: Threshold — This creature gets +7/+7 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_BEAST,
        "Krosan Beast",
        "{3}{G}",
        &["Squirrel", "Beast"],
        1,
        1,
    )
    .with_ability(threshold_pump(7, 7))
}
