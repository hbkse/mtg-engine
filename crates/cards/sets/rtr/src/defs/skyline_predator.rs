use crate::ids::SKYLINE_PREDATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Skyline Predator: Flash (You may cast this spell any time you could cast an instant.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYLINE_PREDATOR,
        "Skyline Predator",
        "{4}{U}{U}",
        &["Drake"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
