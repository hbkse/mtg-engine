use crate::ids::KROVIKAN_SCOUNDREL;
use mtg_engine_core::card::CardDefinition;

// Krovikan Scoundrel
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROVIKAN_SCOUNDREL,
        "Krovikan Scoundrel",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
}
