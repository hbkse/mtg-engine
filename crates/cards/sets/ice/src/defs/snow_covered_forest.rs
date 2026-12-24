use crate::ids::SNOW_COVERED_FOREST;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Forest: ({T}: Add {G}.) A basic snow land (rule
// 205.4g); its land type is Forest.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(SNOW_COVERED_FOREST, "Snow-Covered Forest", ManaType::Green)
        .with_subtypes(&["Forest"])
        .with_supertype(Supertype::Snow)
}
