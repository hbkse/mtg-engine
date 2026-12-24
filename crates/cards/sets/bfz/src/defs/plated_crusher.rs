use crate::ids::PLATED_CRUSHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plated Crusher: Trample
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATED_CRUSHER,
        "Plated Crusher",
        "{4}{G}{G}{G}",
        &["Beast"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Hexproof])
}
