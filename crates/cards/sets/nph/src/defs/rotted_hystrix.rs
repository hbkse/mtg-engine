use crate::ids::ROTTED_HYSTRIX;
use mtg_engine_core::card::CardDefinition;

// Rotted Hystrix:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTED_HYSTRIX,
        "Rotted Hystrix",
        "{4}{G}",
        &["Phyrexian", "Beast"],
        3,
        6,
    )
}
