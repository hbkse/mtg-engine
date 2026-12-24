use crate::ids::SNOW_COVERED_PLAINS;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Plains: ({T}: Add {W}.) A basic snow land (rule 205.4g); its land type is Plains.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(SNOW_COVERED_PLAINS, "Snow-Covered Plains", ManaType::White)
        .with_subtypes(&["Plains"])
        .with_supertype(Supertype::Snow)
}
