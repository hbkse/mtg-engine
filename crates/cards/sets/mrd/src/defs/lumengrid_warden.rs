use crate::ids::LUMENGRID_WARDEN;
use mtg_engine_core::card::CardDefinition;

// Lumengrid Warden: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMENGRID_WARDEN,
        "Lumengrid Warden",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
}
