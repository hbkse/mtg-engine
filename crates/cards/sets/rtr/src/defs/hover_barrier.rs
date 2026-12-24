use crate::ids::HOVER_BARRIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hover Barrier: Defender, flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOVER_BARRIER,
        "Hover Barrier",
        "{2}{U}",
        &["Illusion", "Wall"],
        0,
        6,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
}
