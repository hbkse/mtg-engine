use crate::ids::KYOSHI_WARRIOR_GUARD;
use mtg_engine_core::card::CardDefinition;

// Kyoshi Warrior Guard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYOSHI_WARRIOR_GUARD,
        "Kyoshi Warrior Guard",
        "{1}{W}",
        &["Human", "Warrior", "Ally"],
        2,
        3,
    )
}
