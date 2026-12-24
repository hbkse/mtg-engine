use crate::ids::ORESKOS_SWIFTCLAW;
use mtg_engine_core::card::CardDefinition;

// Oreskos Swiftclaw: (vanilla)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORESKOS_SWIFTCLAW,
        "Oreskos Swiftclaw",
        "{1}{W}",
        &["Cat", "Warrior"],
        3,
        1,
    )
}
