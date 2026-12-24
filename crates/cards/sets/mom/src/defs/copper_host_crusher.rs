use crate::ids::COPPER_HOST_CRUSHER;
use mtg_engine_core::ability::Keyword::{Hexproof, Trample};
use mtg_engine_core::card::CardDefinition;

// Copper Host Crusher: Trample
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COPPER_HOST_CRUSHER,
        "Copper Host Crusher",
        "{6}{G}{G}",
        &["Phyrexian", "Bear", "Rhino"],
        8,
        8,
    )
    .with_keywords(&[Trample, Hexproof])
}
