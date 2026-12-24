use crate::ids::DROMOKA_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Dromoka Warrior:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROMOKA_WARRIOR,
        "Dromoka Warrior",
        "{1}{W}",
        &["Human", "Warrior"],
        3,
        1,
    )
}
