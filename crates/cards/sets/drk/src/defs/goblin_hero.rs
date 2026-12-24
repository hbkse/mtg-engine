use crate::ids::GOBLIN_HERO;
use mtg_engine_core::card::CardDefinition;

// Goblin Hero: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_HERO, "Goblin Hero", "{2}{R}", &["Goblin"], 2, 2)
}
