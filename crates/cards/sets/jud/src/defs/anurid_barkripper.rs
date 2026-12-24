use crate::helpers::*;
use crate::ids::ANURID_BARKRIPPER;
use mtg_engine_core::card::CardDefinition;

// Anurid Barkripper: Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANURID_BARKRIPPER,
        "Anurid Barkripper",
        "{1}{G}{G}",
        &["Frog", "Beast"],
        2,
        2,
    )
    .with_ability(threshold_pump(2, 2))
}
