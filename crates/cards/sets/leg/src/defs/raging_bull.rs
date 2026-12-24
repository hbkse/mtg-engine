use crate::ids::RAGING_BULL;
use mtg_engine_core::card::CardDefinition;

// Raging Bull
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGING_BULL, "Raging Bull", "{2}{R}", &["Ox"], 2, 2)
}
