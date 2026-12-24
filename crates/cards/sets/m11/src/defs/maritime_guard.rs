use crate::ids::MARITIME_GUARD;
use mtg_engine_core::card::CardDefinition;

// Maritime Guard: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARITIME_GUARD,
        "Maritime Guard",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        1,
        3,
    )
}
