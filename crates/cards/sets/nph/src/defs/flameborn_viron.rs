use crate::ids::FLAMEBORN_VIRON;
use mtg_engine_core::card::CardDefinition;

// Flameborn Viron:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEBORN_VIRON,
        "Flameborn Viron",
        "{4}{R}{R}",
        &["Phyrexian", "Insect"],
        6,
        4,
    )
}
