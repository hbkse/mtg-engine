use crate::ids::JERRARD_OF_THE_CLOSED_FIST;
use mtg_engine_core::card::CardDefinition;

// Jerrard of the Closed Fist
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JERRARD_OF_THE_CLOSED_FIST,
        "Jerrard of the Closed Fist",
        "{3}{R}{G}{G}",
        &["Human", "Knight"],
        6,
        5,
    )
    .legendary()
}
