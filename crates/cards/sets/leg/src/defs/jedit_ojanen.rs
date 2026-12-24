use crate::ids::JEDIT_OJANEN;
use mtg_engine_core::card::CardDefinition;

// Jedit Ojanen
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEDIT_OJANEN,
        "Jedit Ojanen",
        "{4}{W}{W}{U}",
        &["Cat", "Warrior"],
        5,
        5,
    )
    .legendary()
}
