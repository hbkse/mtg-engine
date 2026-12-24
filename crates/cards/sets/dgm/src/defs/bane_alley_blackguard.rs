use crate::ids::BANE_ALLEY_BLACKGUARD;
use mtg_engine_core::card::CardDefinition;

// Bane Alley Blackguard:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANE_ALLEY_BLACKGUARD,
        "Bane Alley Blackguard",
        "{1}{B}",
        &["Human", "Rogue"],
        1,
        3,
    )
}
