use crate::ids::ALABASTER_HOST_SANCTIFIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Alabaster Host Sanctifier: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABASTER_HOST_SANCTIFIER,
        "Alabaster Host Sanctifier",
        "{1}{W}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
}
