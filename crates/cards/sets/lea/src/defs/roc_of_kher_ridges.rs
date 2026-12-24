use crate::ids::ROC_OF_KHER_RIDGES;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Roc of Kher Ridges: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROC_OF_KHER_RIDGES,
        "Roc of Kher Ridges",
        "{3}{R}",
        &["Bird"],
        3,
        3,
    )
    .with_keywords(&[Flying])
}
