use crate::ids::BARBARIAN_HORDE;
use mtg_engine_core::card::CardDefinition;

// Barbarian Horde: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_HORDE,
        "Barbarian Horde",
        "{3}{R}",
        &["Human", "Barbarian", "Soldier"],
        3,
        3,
    )
}
