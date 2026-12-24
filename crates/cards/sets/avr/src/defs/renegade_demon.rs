use crate::ids::RENEGADE_DEMON;
use mtg_engine_core::card::CardDefinition;

// Renegade Demon:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_DEMON,
        "Renegade Demon",
        "{3}{B}{B}",
        &["Demon"],
        5,
        3,
    )
}
