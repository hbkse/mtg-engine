use crate::ids::GREAT_HORN_KRUSHOK;
use mtg_engine_core::card::CardDefinition;

// Great-Horn Krushok:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_HORN_KRUSHOK,
        "Great-Horn Krushok",
        "{4}{W}",
        &["Beast"],
        3,
        5,
    )
}
