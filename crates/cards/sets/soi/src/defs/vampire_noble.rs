use crate::ids::VAMPIRE_NOBLE;
use mtg_engine_core::card::CardDefinition;

// Vampire Noble:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_NOBLE,
        "Vampire Noble",
        "{2}{B}",
        &["Vampire", "Noble"],
        3,
        2,
    )
}
