use crate::ids::SCORIA_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Scoria Elemental:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORIA_ELEMENTAL,
        "Scoria Elemental",
        "{4}{R}",
        &["Elemental"],
        6,
        1,
    )
}
