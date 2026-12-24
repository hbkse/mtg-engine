use crate::ids::SHINING_AEROSAUR;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Shining Aerosaur: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINING_AEROSAUR,
        "Shining Aerosaur",
        "{4}{W}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_keywords(&[Flying])
}
