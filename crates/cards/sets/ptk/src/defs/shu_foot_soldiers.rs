use crate::ids::SHU_FOOT_SOLDIERS;
use mtg_engine_core::card::CardDefinition;

// Shu Foot Soldiers: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_FOOT_SOLDIERS,
        "Shu Foot Soldiers",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
}
