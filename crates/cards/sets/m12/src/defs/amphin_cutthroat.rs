use crate::ids::AMPHIN_CUTTHROAT;
use mtg_engine_core::card::CardDefinition;

// Amphin Cutthroat: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMPHIN_CUTTHROAT,
        "Amphin Cutthroat",
        "{3}{U}",
        &["Salamander", "Rogue"],
        2,
        4,
    )
}
