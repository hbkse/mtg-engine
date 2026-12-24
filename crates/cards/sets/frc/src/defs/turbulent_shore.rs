use crate::helpers::*;
use crate::ids::TURBULENT_SHORE;
use mtg_engine_core::card::CardDefinition;

// Turbulent Shore: ({T}: Add {W} or {U}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(TURBULENT_SHORE, "Turbulent Shore", ["Plains", "Island"])
}
