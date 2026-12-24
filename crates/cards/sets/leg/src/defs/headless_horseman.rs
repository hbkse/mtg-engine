use crate::ids::HEADLESS_HORSEMAN;
use mtg_engine_core::card::CardDefinition;

// Headless Horseman
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADLESS_HORSEMAN,
        "Headless Horseman",
        "{2}{B}",
        &["Zombie", "Knight"],
        2,
        2,
    )
}
