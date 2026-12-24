use crate::ids::NIGHTGUARD_PATROL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Nightguard Patrol: First strike, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTGUARD_PATROL,
        "Nightguard Patrol",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
}
