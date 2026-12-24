use crate::ids::FORTIFIED_RAMPART;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Fortified Rampart: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORTIFIED_RAMPART,
        "Fortified Rampart",
        "{1}{W}",
        &["Wall"],
        0,
        6,
    )
    .with_keywords(&[Keyword::Defender])
}
