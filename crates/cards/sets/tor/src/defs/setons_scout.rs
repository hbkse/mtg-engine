use crate::helpers::*;
use crate::ids::SETONS_SCOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Seton's Scout: Reach (This creature can block creatures with flying.)
// Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SETONS_SCOUT,
        "Seton's Scout",
        "{1}{G}",
        &["Centaur", "Druid", "Scout", "Archer"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(threshold_pump(2, 2))
}
