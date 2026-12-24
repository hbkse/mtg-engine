use crate::ids::DAKMOR_SCORPION;
use mtg_engine_core::card::CardDefinition;

// Dakmor Scorpion: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAKMOR_SCORPION,
        "Dakmor Scorpion",
        "{1}{B}",
        &["Scorpion"],
        2,
        1,
    )
}
