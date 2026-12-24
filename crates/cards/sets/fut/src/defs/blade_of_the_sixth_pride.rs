use crate::ids::BLADE_OF_THE_SIXTH_PRIDE;
use mtg_engine_core::card::CardDefinition;

// Blade of the Sixth Pride
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_OF_THE_SIXTH_PRIDE,
        "Blade of the Sixth Pride",
        "{1}{W}",
        &["Cat", "Rebel"],
        3,
        1,
    )
}
