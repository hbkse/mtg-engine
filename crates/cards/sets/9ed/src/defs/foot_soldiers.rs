use crate::ids::FOOT_SOLDIERS;
use mtg_engine_core::card::CardDefinition;

// Foot Soldiers: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOOT_SOLDIERS,
        "Foot Soldiers",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
}
