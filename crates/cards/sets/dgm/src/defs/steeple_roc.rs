use crate::ids::STEEPLE_ROC;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Steeple Roc: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEPLE_ROC, "Steeple Roc", "{4}{W}", &["Bird"], 3, 1)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
