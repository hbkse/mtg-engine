use crate::ids::PEGASUS_CHARGER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Pegasus Charger: Flying (This creature can't be blocked except by creatures with flying or reach.)
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEGASUS_CHARGER,
        "Pegasus Charger",
        "{2}{W}",
        &["Pegasus"],
        2,
        1,
    )
    .with_keywords(&[Flying, FirstStrike])
}
