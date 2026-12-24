use crate::ids::SENTINEL_SPIDER;
use mtg_engine_core::ability::Keyword::{Reach, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Sentinel Spider: Reach, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINEL_SPIDER,
        "Sentinel Spider",
        "{3}{G}{G}",
        &["Spider"],
        4,
        4,
    )
    .with_keywords(&[Reach, Vigilance])
}
