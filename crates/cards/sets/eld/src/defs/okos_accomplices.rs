use crate::ids::OKOS_ACCOMPLICES;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Oko's Accomplices: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKOS_ACCOMPLICES,
        "Oko's Accomplices",
        "{2}{U}",
        &["Faerie"],
        2,
        3,
    )
    .with_keywords(&[Flying])
}
