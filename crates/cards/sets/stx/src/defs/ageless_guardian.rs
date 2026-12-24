use crate::ids::AGELESS_GUARDIAN;
use mtg_engine_core::card::CardDefinition;

// Ageless Guardian:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGELESS_GUARDIAN,
        "Ageless Guardian",
        "{1}{W}",
        &["Spirit", "Soldier"],
        1,
        4,
    )
}
