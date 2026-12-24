use crate::ids::MERFOLK_OF_THE_PEARL_TRIDENT;
use mtg_engine_core::card::CardDefinition;

// Merfolk of the Pearl Trident: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_OF_THE_PEARL_TRIDENT,
        "Merfolk of the Pearl Trident",
        "{U}",
        &["Merfolk"],
        1,
        1,
    )
}
