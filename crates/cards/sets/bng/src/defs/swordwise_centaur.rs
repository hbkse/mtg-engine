use crate::ids::SWORDWISE_CENTAUR;
use mtg_engine_core::card::CardDefinition;

// Swordwise Centaur: (no abilities)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORDWISE_CENTAUR,
        "Swordwise Centaur",
        "{G}{G}",
        &["Centaur", "Warrior"],
        3,
        2,
    )
}
