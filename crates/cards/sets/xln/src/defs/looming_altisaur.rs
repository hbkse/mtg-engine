use crate::ids::LOOMING_ALTISAUR;
use mtg_engine_core::card::CardDefinition;

// Looming Altisaur:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOMING_ALTISAUR,
        "Looming Altisaur",
        "{3}{W}",
        &["Dinosaur"],
        1,
        7,
    )
}
