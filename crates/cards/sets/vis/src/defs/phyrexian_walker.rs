use crate::ids::PHYREXIAN_WALKER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Phyrexian Walker: vanilla 0/3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_WALKER,
        "Phyrexian Walker",
        "{0}",
        &["Phyrexian", "Construct"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
}
