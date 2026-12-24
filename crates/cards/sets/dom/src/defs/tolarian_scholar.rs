use crate::ids::TOLARIAN_SCHOLAR;
use mtg_engine_core::card::CardDefinition;

// Tolarian Scholar: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_SCHOLAR,
        "Tolarian Scholar",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
}
