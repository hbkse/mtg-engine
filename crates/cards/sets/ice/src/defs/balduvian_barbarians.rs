use crate::ids::BALDUVIAN_BARBARIANS;
use mtg_engine_core::card::CardDefinition;

// Balduvian Barbarians: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_BARBARIANS,
        "Balduvian Barbarians",
        "{1}{R}{R}",
        &["Human", "Barbarian"],
        3,
        2,
    )
}
