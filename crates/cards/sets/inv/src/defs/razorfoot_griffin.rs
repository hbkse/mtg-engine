use crate::ids::RAZORFOOT_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Razorfoot Griffin: Flying (This creature can't be blocked except by creatures with flying or reach.)
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORFOOT_GRIFFIN,
        "Razorfoot Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying, FirstStrike])
}
