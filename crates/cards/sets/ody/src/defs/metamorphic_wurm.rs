use crate::helpers::*;
use crate::ids::METAMORPHIC_WURM;
use mtg_engine_core::card::CardDefinition;

// Metamorphic Wurm: Threshold — This creature gets +4/+4 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METAMORPHIC_WURM,
        "Metamorphic Wurm",
        "{3}{G}{G}",
        &["Elephant", "Wurm"],
        3,
        3,
    )
    .with_ability(threshold_pump(4, 4))
}
