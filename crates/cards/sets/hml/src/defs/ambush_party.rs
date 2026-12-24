use crate::ids::AMBUSH_PARTY;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Ambush Party: First strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBUSH_PARTY,
        "Ambush Party",
        "{4}{R}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[FirstStrike, Haste])
}
