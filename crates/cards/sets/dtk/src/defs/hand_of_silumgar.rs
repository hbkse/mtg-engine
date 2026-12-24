use crate::ids::HAND_OF_SILUMGAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hand of Silumgar: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAND_OF_SILUMGAR,
        "Hand of Silumgar",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
