use crate::ids::VENERABLE_LAMMASU;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Venerable Lammasu: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERABLE_LAMMASU,
        "Venerable Lammasu",
        "{6}{W}",
        &["Lammasu"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
