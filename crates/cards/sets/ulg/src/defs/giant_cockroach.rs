use crate::ids::GIANT_COCKROACH;
use mtg_engine_core::card::CardDefinition;

// Giant Cockroach: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_COCKROACH,
        "Giant Cockroach",
        "{3}{B}",
        &["Insect"],
        4,
        2,
    )
}
