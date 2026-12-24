use crate::helpers::*;
use crate::ids::SPRINGING_TIGER;
use mtg_engine_core::card::CardDefinition;

// Springing Tiger: Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPRINGING_TIGER, "Springing Tiger", "{3}{G}", &["Cat"], 3, 3)
        .with_ability(threshold_pump(2, 2))
}
