use crate::ids::WATER_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Water Elemental: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATER_ELEMENTAL,
        "Water Elemental",
        "{3}{U}{U}",
        &["Elemental"],
        5,
        4,
    )
}
