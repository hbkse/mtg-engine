use crate::ids::GOBLIN_BULLY;
use mtg_engine_core::card::CardDefinition;

// Goblin Bully: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_BULLY, "Goblin Bully", "{1}{R}", &["Goblin"], 2, 1)
}
