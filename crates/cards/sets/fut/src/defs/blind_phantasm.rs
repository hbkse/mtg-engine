use crate::ids::BLIND_PHANTASM;
use mtg_engine_core::card::CardDefinition;

// Blind Phantasm
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIND_PHANTASM,
        "Blind Phantasm",
        "{2}{U}",
        &["Illusion"],
        2,
        3,
    )
}
