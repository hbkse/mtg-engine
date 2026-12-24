use crate::ids::PRAKHATA_CLUB_SECURITY;
use mtg_engine_core::card::CardDefinition;

// Prakhata Club Security:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRAKHATA_CLUB_SECURITY,
        "Prakhata Club Security",
        "{3}{B}",
        &["Aetherborn", "Warrior"],
        3,
        4,
    )
}
