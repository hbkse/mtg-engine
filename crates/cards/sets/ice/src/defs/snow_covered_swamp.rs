use crate::ids::SNOW_COVERED_SWAMP;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Swamp: ({T}: Add {B}.) A basic snow land (rule 205.4g); its land type is Swamp.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(SNOW_COVERED_SWAMP, "Snow-Covered Swamp", ManaType::Black)
        .with_subtypes(&["Swamp"])
        .with_supertype(Supertype::Snow)
}
