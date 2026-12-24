use crate::helpers::*;
use crate::ids::TURBULENT_WETLANDS;
use mtg_engine_core::card::CardDefinition;

// Turbulent Wetlands: ({T}: Add {U} or {B}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(
        TURBULENT_WETLANDS,
        "Turbulent Wetlands",
        ["Island", "Swamp"],
    )
}
