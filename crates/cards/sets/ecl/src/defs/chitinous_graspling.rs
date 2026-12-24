use crate::ids::CHITINOUS_GRASPLING;
use mtg_engine_core::ability::Keyword::{Changeling, Reach};
use mtg_engine_core::card::CardDefinition;

// Chitinous Graspling: Changeling (This card is every creature type.)
// Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITINOUS_GRASPLING,
        "Chitinous Graspling",
        "{3}{G/U}",
        &["Shapeshifter"],
        3,
        4,
    )
    .with_keywords(&[Changeling, Reach])
}
