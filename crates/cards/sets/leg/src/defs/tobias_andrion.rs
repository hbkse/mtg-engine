use crate::ids::TOBIAS_ANDRION;
use mtg_engine_core::card::CardDefinition;

// Tobias Andrion
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOBIAS_ANDRION,
        "Tobias Andrion",
        "{3}{W}{U}",
        &["Human", "Advisor"],
        4,
        4,
    )
    .legendary()
}
