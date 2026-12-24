use crate::ids::OBSIDIAN_GIANT;
use mtg_engine_core::card::CardDefinition;

// Obsidian Giant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OBSIDIAN_GIANT, "Obsidian Giant", "{4}{R}", &["Giant"], 4, 4)
}
