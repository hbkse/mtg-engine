use crate::ids::BARONY_VAMPIRE;
use mtg_engine_core::card::CardDefinition;

// Barony Vampire: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARONY_VAMPIRE,
        "Barony Vampire",
        "{2}{B}",
        &["Vampire"],
        3,
        2,
    )
}
