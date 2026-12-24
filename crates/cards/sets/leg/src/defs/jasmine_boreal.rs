use crate::ids::JASMINE_BOREAL;
use mtg_engine_core::card::CardDefinition;

// Jasmine Boreal:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JASMINE_BOREAL,
        "Jasmine Boreal",
        "{3}{G}{W}",
        &["Human"],
        4,
        5,
    )
    .legendary()
}
