use crate::ids::HIGHBORN_VAMPIRE;
use mtg_engine_core::card::CardDefinition;

// Highborn Vampire: vanilla 4/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGHBORN_VAMPIRE,
        "Highborn Vampire",
        "{3}{B}",
        &["Vampire", "Warrior"],
        4,
        3,
    )
}
