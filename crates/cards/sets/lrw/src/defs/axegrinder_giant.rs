use crate::ids::AXEGRINDER_GIANT;
use mtg_engine_core::card::CardDefinition;

// Axegrinder Giant:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXEGRINDER_GIANT,
        "Axegrinder Giant",
        "{4}{R}{R}",
        &["Giant", "Warrior"],
        6,
        4,
    )
}
