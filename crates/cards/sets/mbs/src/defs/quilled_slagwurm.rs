use crate::ids::QUILLED_SLAGWURM;
use mtg_engine_core::card::CardDefinition;

// Quilled Slagwurm:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILLED_SLAGWURM,
        "Quilled Slagwurm",
        "{4}{G}{G}{G}",
        &["Phyrexian", "Wurm"],
        8,
        8,
    )
}
