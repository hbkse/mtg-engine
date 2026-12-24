use crate::ids::SNOW_COVERED_MOUNTAIN;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Mountain: ({T}: Add {R}.) A basic snow land (rule 205.4g); its land type is Mountain.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(
        SNOW_COVERED_MOUNTAIN,
        "Snow-Covered Mountain",
        ManaType::Red,
    )
    .with_subtypes(&["Mountain"])
    .with_supertype(Supertype::Snow)
}
