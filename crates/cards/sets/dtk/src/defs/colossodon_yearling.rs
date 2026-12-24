use crate::ids::COLOSSODON_YEARLING;

use mtg_engine_core::card::*;

// Colossodon Yearling:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSODON_YEARLING,
        "Colossodon Yearling",
        "{2}{G}",
        &["Beast"],
        2,
        4,
    )
}
