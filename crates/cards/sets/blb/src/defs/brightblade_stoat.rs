use crate::ids::BRIGHTBLADE_STOAT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Brightblade Stoat: First strike, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTBLADE_STOAT,
        "Brightblade Stoat",
        "{1}{W}",
        &["Weasel", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike, Lifelink])
}
