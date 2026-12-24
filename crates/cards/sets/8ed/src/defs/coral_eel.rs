use crate::ids::CORAL_EEL;
use mtg_engine_core::card::CardDefinition;

// Coral Eel: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORAL_EEL, "Coral Eel", "{1}{U}", &["Fish"], 2, 1)
}
