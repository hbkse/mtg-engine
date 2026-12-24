use crate::ids::ALABORN_TROOPER;
use mtg_engine_core::card::CardDefinition;

// Alaborn Trooper: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALABORN_TROOPER,
        "Alaborn Trooper",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
}
