use crate::ids::CAELORNA_CORAL_TYRANT;
use mtg_engine_core::card::CardDefinition;

// Caelorna, Coral Tyrant (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAELORNA_CORAL_TYRANT,
        "Caelorna, Coral Tyrant",
        "{1}{U}",
        &["Octopus"],
        0,
        8,
    )
    .legendary()
}
