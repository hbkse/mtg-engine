use crate::ids::SNOW_COVERED_WASTES;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Snow-Covered Wastes: {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::basic_land(
        SNOW_COVERED_WASTES,
        "Snow-Covered Wastes",
        ManaType::Colorless,
    )
    // Wastes isn't a land type (rule 205.3i).
    .with_subtypes(&[])
    .with_supertype(Supertype::Snow)
}
