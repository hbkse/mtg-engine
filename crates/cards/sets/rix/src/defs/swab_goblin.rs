use crate::ids::SWAB_GOBLIN;
use mtg_engine_core::card::CardDefinition;

// Swab Goblin: vanilla 2/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWAB_GOBLIN,
        "Swab Goblin",
        "{1}{R}",
        &["Goblin", "Pirate"],
        2,
        2,
    )
}
