use crate::ids::ALABASTER_KIRIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Alabaster Kirin: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABASTER_KIRIN,
        "Alabaster Kirin",
        "{3}{W}",
        &["Kirin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
