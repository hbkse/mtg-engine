use crate::ids::SKYSHROUD_FALCON;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Skyshroud Falcon: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_FALCON,
        "Skyshroud Falcon",
        "{1}{W}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Flying, Vigilance])
}
