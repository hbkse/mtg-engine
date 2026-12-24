use crate::ids::NESSIAN_COURSER;
use mtg_engine_core::card::CardDefinition;

// Nessian Courser:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NESSIAN_COURSER,
        "Nessian Courser",
        "{2}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
}
