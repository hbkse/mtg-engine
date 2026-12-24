use crate::ids::WALL_OF_VINES;
use mtg_engine_core::ability::Keyword::{Defender, Reach};
use mtg_engine_core::card::CardDefinition;

// Wall of Vines: Defender (This creature can't attack.)
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_VINES,
        "Wall of Vines",
        "{G}",
        &["Plant", "Wall"],
        0,
        3,
    )
    .with_keywords(&[Defender, Reach])
}
