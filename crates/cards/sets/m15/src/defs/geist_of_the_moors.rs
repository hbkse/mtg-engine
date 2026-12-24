use crate::ids::GEIST_OF_THE_MOORS;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Geist of the Moors: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_OF_THE_MOORS,
        "Geist of the Moors",
        "{1}{W}{W}",
        &["Spirit"],
        3,
        1,
    )
    .with_keywords(&[Flying])
}
