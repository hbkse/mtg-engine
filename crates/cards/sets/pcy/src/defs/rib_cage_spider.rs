use crate::ids::RIB_CAGE_SPIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rib Cage Spider: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIB_CAGE_SPIDER,
        "Rib Cage Spider",
        "{2}{G}",
        &["Spider"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
