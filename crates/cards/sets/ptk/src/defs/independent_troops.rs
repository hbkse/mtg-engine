use crate::ids::INDEPENDENT_TROOPS;
use mtg_engine_core::card::CardDefinition;

// Independent Troops: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDEPENDENT_TROOPS,
        "Independent Troops",
        "{1}{R}",
        &["Human", "Soldier"],
        2,
        1,
    )
}
