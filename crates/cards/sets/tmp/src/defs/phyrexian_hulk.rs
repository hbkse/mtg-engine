use crate::ids::PHYREXIAN_HULK;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Phyrexian Hulk: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_HULK,
        "Phyrexian Hulk",
        "{6}",
        &["Phyrexian", "Golem"],
        5,
        4,
    )
    .also_type(Artifact)
}
