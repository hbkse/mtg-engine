use crate::ids::BALDUVIAN_BEARS;
use mtg_engine_core::card::CardDefinition;

// Balduvian Bears: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_BEARS,
        "Balduvian Bears",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
}
