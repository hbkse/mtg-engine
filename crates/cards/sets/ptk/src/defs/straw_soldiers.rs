use crate::ids::STRAW_SOLDIERS;
use mtg_engine_core::card::CardDefinition;

// Straw Soldiers: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRAW_SOLDIERS,
        "Straw Soldiers",
        "{1}{U}",
        &["Scarecrow", "Soldier"],
        1,
        3,
    )
}
