use crate::ids::EAGER_CADET;
use mtg_engine_core::card::CardDefinition;

// Eager Cadet: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAGER_CADET,
        "Eager Cadet",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
}
