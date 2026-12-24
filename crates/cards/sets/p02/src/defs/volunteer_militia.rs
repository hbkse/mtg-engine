use crate::ids::VOLUNTEER_MILITIA;
use mtg_engine_core::card::CardDefinition;

// Volunteer Militia: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLUNTEER_MILITIA,
        "Volunteer Militia",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
}
