use crate::ids::GLORY_SEEKER;
use mtg_engine_core::card::CardDefinition;

// Glory Seeker: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORY_SEEKER,
        "Glory Seeker",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
}
