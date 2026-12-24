use crate::ids::KINDERCATCH;
use mtg_engine_core::card::*;

// Kindercatch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINDERCATCH,
        "Kindercatch",
        "{3}{G}{G}{G}",
        &["Spirit"],
        6,
        6,
    )
}
