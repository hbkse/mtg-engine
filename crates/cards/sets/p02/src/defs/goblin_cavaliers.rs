use crate::ids::GOBLIN_CAVALIERS;
use mtg_engine_core::card::CardDefinition;

// Goblin Cavaliers: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CAVALIERS,
        "Goblin Cavaliers",
        "{2}{R}",
        &["Goblin"],
        3,
        2,
    )
}
