use crate::ids::CAPITAL_GUARD;
use mtg_engine_core::card::CardDefinition;

// Capital Guard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPITAL_GUARD,
        "Capital Guard",
        "{1}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
}
