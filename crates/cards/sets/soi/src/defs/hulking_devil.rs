use crate::ids::HULKING_DEVIL;
use mtg_engine_core::card::CardDefinition;

// Hulking Devil:
pub fn card() -> CardDefinition {
    CardDefinition::creature(HULKING_DEVIL, "Hulking Devil", "{3}{R}", &["Devil"], 5, 2)
}
