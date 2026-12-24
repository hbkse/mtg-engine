use crate::ids::GUTTER_SKULK;
use mtg_engine_core::card::CardDefinition;

// Gutter Skulk:
// Gutter Skulk
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTTER_SKULK,
        "Gutter Skulk",
        "{1}{B}",
        &["Zombie", "Rat"],
        2,
        2,
    )
}
