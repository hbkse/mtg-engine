use crate::ids::CLOUD_CRUSADER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Cloud Crusader: Flying
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUD_CRUSADER,
        "Cloud Crusader",
        "{2}{W}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Flying, FirstStrike])
}
