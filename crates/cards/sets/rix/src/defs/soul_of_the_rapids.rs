use crate::ids::SOUL_OF_THE_RAPIDS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Soul of the Rapids: Flying
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_OF_THE_RAPIDS,
        "Soul of the Rapids",
        "{3}{U}{U}",
        &["Elemental"],
        3,
        2,
    )
    .with_keywords(&[Flying, Hexproof])
}
