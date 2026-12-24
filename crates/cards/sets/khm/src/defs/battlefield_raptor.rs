use crate::ids::BATTLEFIELD_RAPTOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Battlefield Raptor: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFIELD_RAPTOR,
        "Battlefield Raptor",
        "{W}",
        &["Bird"],
        1,
        2,
    )
    .with_keywords(&[Flying, FirstStrike])
}
