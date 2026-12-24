use crate::ids::FEMEREF_SCOUTS;
use mtg_engine_core::card::CardDefinition;

// Femeref Scouts: vanilla 1/4.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEMEREF_SCOUTS,
        "Femeref Scouts",
        "{2}{W}",
        &["Human", "Scout"],
        1,
        4,
    )
}
