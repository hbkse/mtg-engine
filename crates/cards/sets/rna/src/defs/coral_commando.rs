use crate::ids::CORAL_COMMANDO;
use mtg_engine_core::card::CardDefinition;

// Coral Commando:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORAL_COMMANDO,
        "Coral Commando",
        "{2}{U}",
        &["Merfolk", "Warrior"],
        3,
        2,
    )
}
