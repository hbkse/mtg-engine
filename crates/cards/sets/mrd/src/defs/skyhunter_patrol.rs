use crate::ids::SKYHUNTER_PATROL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Skyhunter Patrol: Flying, first strike (This creature can't be blocked except by creatures with flying or reach, and it deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYHUNTER_PATROL,
        "Skyhunter Patrol",
        "{2}{W}{W}",
        &["Cat", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Flying, FirstStrike])
}
