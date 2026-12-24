use crate::ids::QUAKESTRIDER_CERATOPS;
use mtg_engine_core::card::CardDefinition;

// Quakestrider Ceratops: vanilla 12/8.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAKESTRIDER_CERATOPS,
        "Quakestrider Ceratops",
        "{3}{G}{G}{G}",
        &["Dinosaur"],
        12,
        8,
    )
}
