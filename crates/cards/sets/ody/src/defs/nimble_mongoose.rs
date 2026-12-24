use crate::helpers::*;
use crate::ids::NIMBLE_MONGOOSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Nimble Mongoose: Shroud (This creature can't be the target of spells or abilities.)
// Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_MONGOOSE,
        "Nimble Mongoose",
        "{G}",
        &["Mongoose"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(threshold_pump(2, 2))
}
