use crate::ids::TRITON_SHORETHIEF;
use mtg_engine_core::card::CardDefinition;

// Triton Shorethief: vanilla 1/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRITON_SHORETHIEF,
        "Triton Shorethief",
        "{U}",
        &["Merfolk", "Rogue"],
        1,
        2,
    )
}
