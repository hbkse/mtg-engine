use crate::ids::GARRUKS_GOREHORN;
use mtg_engine_core::card::CardDefinition;

// Garruk's Gorehorn: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRUKS_GOREHORN,
        "Garruk's Gorehorn",
        "{4}{G}",
        &["Beast"],
        7,
        3,
    )
}
