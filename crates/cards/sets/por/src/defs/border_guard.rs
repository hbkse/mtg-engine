use crate::ids::BORDER_GUARD;
use mtg_engine_core::card::CardDefinition;

// Border Guard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORDER_GUARD,
        "Border Guard",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
}
