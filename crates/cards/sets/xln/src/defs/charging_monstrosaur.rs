use crate::ids::CHARGING_MONSTROSAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Charging Monstrosaur: Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_MONSTROSAUR,
        "Charging Monstrosaur",
        "{4}{R}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
}
