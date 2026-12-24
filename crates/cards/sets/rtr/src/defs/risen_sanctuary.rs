use crate::ids::RISEN_SANCTUARY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Risen Sanctuary: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISEN_SANCTUARY,
        "Risen Sanctuary",
        "{5}{G}{W}",
        &["Elemental"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Vigilance])
}
