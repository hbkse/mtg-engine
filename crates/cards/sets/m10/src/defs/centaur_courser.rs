use crate::ids::CENTAUR_COURSER;
use mtg_engine_core::card::CardDefinition;

// Centaur Courser: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_COURSER,
        "Centaur Courser",
        "{2}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
}
