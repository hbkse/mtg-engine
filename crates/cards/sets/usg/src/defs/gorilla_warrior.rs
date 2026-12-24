use crate::ids::GORILLA_WARRIOR;
use mtg_engine_core::card::CardDefinition;

// Gorilla Warrior:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORILLA_WARRIOR,
        "Gorilla Warrior",
        "{2}{G}",
        &["Ape", "Warrior"],
        3,
        2,
    )
}
