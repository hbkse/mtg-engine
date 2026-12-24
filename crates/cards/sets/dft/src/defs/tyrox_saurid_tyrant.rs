use crate::ids::TYROX_SAURID_TYRANT;
use mtg_engine_core::card::CardDefinition;

// Tyrox, Saurid Tyrant: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYROX_SAURID_TYRANT,
        "Tyrox, Saurid Tyrant",
        "{1}{R}",
        &["Dinosaur", "Warrior"],
        4,
        1,
    )
    .legendary()
}
