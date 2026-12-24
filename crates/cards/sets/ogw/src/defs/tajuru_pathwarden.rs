use crate::ids::TAJURU_PATHWARDEN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Tajuru Pathwarden: Vigilance, trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_PATHWARDEN,
        "Tajuru Pathwarden",
        "{4}{G}",
        &["Elf", "Warrior", "Ally"],
        5,
        4,
    )
    .with_keywords(&[Vigilance, Trample])
}
