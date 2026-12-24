use crate::ids::ALABORN_GRENADIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Alaborn Grenadier: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABORN_GRENADIER,
        "Alaborn Grenadier",
        "{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
}
