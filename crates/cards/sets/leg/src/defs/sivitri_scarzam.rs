use crate::ids::SIVITRI_SCARZAM;
use mtg_engine_core::card::CardDefinition;

// Sivitri Scarzam
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIVITRI_SCARZAM,
        "Sivitri Scarzam",
        "{5}{U}{B}",
        &["Human"],
        6,
        4,
    )
    .legendary()
}
