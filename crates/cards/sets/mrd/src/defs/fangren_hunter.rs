use crate::ids::FANGREN_HUNTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Fangren Hunter: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANGREN_HUNTER,
        "Fangren Hunter",
        "{3}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
}
