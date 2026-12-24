use crate::ids::PRIMAL_HUNTBEAST;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;

// Primal Huntbeast: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMAL_HUNTBEAST,
        "Primal Huntbeast",
        "{3}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_keywords(&[Hexproof])
}
