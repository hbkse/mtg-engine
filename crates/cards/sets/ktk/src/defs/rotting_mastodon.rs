use crate::ids::ROTTING_MASTODON;
use mtg_engine_core::card::CardDefinition;

// Rotting Mastodon:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTING_MASTODON,
        "Rotting Mastodon",
        "{4}{B}",
        &["Zombie", "Elephant"],
        2,
        8,
    )
}
