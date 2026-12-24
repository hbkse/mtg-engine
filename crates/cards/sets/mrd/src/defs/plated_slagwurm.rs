use crate::ids::PLATED_SLAGWURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Plated Slagwurm: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATED_SLAGWURM,
        "Plated Slagwurm",
        "{4}{G}{G}{G}",
        &["Wurm"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Hexproof])
}
