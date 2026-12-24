use crate::ids::QUAKETUSK_BOAR;
use mtg_engine_core::ability::Keyword::{Haste, Reach, Trample};
use mtg_engine_core::card::CardDefinition;

// Quaketusk Boar: Reach, trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAKETUSK_BOAR,
        "Quaketusk Boar",
        "{3}{R}{R}",
        &["Elemental", "Boar"],
        5,
        5,
    )
    .with_keywords(&[Reach, Trample, Haste])
}
