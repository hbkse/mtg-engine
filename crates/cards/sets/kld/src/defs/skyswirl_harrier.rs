use crate::ids::SKYSWIRL_HARRIER;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Skyswirl Harrier: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSWIRL_HARRIER,
        "Skyswirl Harrier",
        "{4}{W}",
        &["Bird"],
        3,
        4,
    )
    .with_keywords(&[Flying])
}
