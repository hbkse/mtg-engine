use crate::ids::ANCIENT_BRONTODON;
use mtg_engine_core::card::*;

// Ancient Brontodon:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_BRONTODON,
        "Ancient Brontodon",
        "{6}{G}{G}",
        &["Dinosaur"],
        9,
        9,
    )
}
