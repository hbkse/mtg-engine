use crate::ids::FIGHTING_DRAKE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Fighting Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIGHTING_DRAKE,
        "Fighting Drake",
        "{2}{U}{U}",
        &["Drake"],
        2,
        4,
    )
    .with_keywords(&[Flying])
}
