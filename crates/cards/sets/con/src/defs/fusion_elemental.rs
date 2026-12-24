use crate::ids::FUSION_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Fusion Elemental:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUSION_ELEMENTAL,
        "Fusion Elemental",
        "{W}{U}{B}{R}{G}",
        &["Elemental"],
        8,
        8,
    )
}
