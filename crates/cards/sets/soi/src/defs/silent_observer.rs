use crate::ids::SILENT_OBSERVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Silent Observer: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_OBSERVER,
        "Silent Observer",
        "{3}{U}",
        &["Spirit"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Flying])
}
