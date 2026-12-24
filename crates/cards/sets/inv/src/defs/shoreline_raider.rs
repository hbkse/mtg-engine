use crate::ids::SHORELINE_RAIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shoreline Raider: Protection from Kavu
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORELINE_RAIDER,
        "Shoreline Raider",
        "{2}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Kavu"),
    ))
}
