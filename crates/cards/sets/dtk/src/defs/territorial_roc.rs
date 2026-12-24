use crate::ids::TERRITORIAL_ROC;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Territorial Roc: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_ROC,
        "Territorial Roc",
        "{1}{W}",
        &["Bird"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
