use crate::ids::ELITE_VANGUARD;
use mtg_engine_core::card::CardDefinition;

// Elite Vanguard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_VANGUARD,
        "Elite Vanguard",
        "{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
}
