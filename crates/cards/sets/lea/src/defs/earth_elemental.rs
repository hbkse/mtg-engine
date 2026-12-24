use crate::ids::EARTH_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Earth Elemental: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_ELEMENTAL,
        "Earth Elemental",
        "{3}{R}{R}",
        &["Elemental"],
        4,
        5,
    )
}
