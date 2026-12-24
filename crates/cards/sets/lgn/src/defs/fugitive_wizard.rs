use crate::ids::FUGITIVE_WIZARD;
use mtg_engine_core::card::CardDefinition;

// Fugitive Wizard: vanilla 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUGITIVE_WIZARD,
        "Fugitive Wizard",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
}
