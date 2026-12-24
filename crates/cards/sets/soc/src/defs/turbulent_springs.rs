use crate::helpers::*;
use crate::ids::TURBULENT_SPRINGS;
use mtg_engine_core::card::CardDefinition;

// Turbulent Springs: ({T}: Add {U} or {R}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(
        TURBULENT_SPRINGS,
        "Turbulent Springs",
        ["Island", "Mountain"],
    )
}
