use crate::ids::SOUTHERN_ELEPHANT;
use mtg_engine_core::card::CardDefinition;

// Southern Elephant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUTHERN_ELEPHANT,
        "Southern Elephant",
        "{3}{G}",
        &["Elephant"],
        3,
        4,
    )
}
