use crate::ids::CORAL_MERFOLK;
use mtg_engine_core::card::CardDefinition;

// Coral Merfolk: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORAL_MERFOLK, "Coral Merfolk", "{1}{U}", &["Merfolk"], 2, 1)
}
