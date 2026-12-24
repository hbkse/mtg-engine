use crate::ids::LOAMDRAGGER_GIANT;
use mtg_engine_core::card::CardDefinition;

// Loamdragger Giant:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOAMDRAGGER_GIANT,
        "Loamdragger Giant",
        "{4}{R/G}{R/G}{R/G}",
        &["Giant", "Warrior"],
        7,
        6,
    )
}
