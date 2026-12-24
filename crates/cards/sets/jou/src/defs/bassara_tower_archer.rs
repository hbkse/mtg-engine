use crate::ids::BASSARA_TOWER_ARCHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bassara Tower Archer: Reach, hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASSARA_TOWER_ARCHER,
        "Bassara Tower Archer",
        "{G}{G}",
        &["Human", "Archer"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Hexproof])
}
