use crate::ids::DROSS_CROCODILE;
use mtg_engine_core::card::CardDefinition;

// Dross Crocodile: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROSS_CROCODILE,
        "Dross Crocodile",
        "{3}{B}",
        &["Zombie", "Crocodile"],
        5,
        1,
    )
}
