use crate::ids::GRAPPLER_SPIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Grappler Spider: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAPPLER_SPIDER,
        "Grappler Spider",
        "{1}{G}",
        &["Spider"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Reach])
}
