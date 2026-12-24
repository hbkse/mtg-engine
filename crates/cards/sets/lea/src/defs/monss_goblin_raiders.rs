use crate::ids::MONSS_GOBLIN_RAIDERS;
use mtg_engine_core::card::CardDefinition;

// Mons's Goblin Raiders: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONSS_GOBLIN_RAIDERS,
        "Mons's Goblin Raiders",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
}
