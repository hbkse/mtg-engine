use crate::ids::NEEDLETHORN_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Needlethorn Drake: Flying, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLETHORN_DRAKE,
        "Needlethorn Drake",
        "{G}{U}",
        &["Drake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
}
