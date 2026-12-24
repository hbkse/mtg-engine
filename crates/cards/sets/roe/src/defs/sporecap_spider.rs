use crate::ids::SPORECAP_SPIDER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Sporecap Spider: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPORECAP_SPIDER,
        "Sporecap Spider",
        "{2}{G}",
        &["Spider"],
        1,
        5,
    )
    .with_keywords(&[Reach])
}
