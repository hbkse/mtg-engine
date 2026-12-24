use crate::ids::SNOW_COVERED_ISLAND;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Island: ({T}: Add {U}.) A basic snow land (rule 205.4g); its land type is Island.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(SNOW_COVERED_ISLAND, "Snow-Covered Island", ManaType::Blue)
        .with_subtypes(&["Island"])
        .with_supertype(Supertype::Snow)
}
