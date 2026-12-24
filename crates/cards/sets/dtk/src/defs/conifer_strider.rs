use crate::ids::CONIFER_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Conifer Strider: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONIFER_STRIDER,
        "Conifer Strider",
        "{3}{G}",
        &["Elemental"],
        5,
        1,
    )
    .with_keywords(&[Keyword::Hexproof])
}
