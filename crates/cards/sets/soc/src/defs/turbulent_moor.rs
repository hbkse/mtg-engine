use crate::helpers::*;
use crate::ids::TURBULENT_MOOR;
use mtg_engine_core::card::CardDefinition;

// Turbulent Moor: ({T}: Add {W} or {B}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(TURBULENT_MOOR, "Turbulent Moor", ["Plains", "Swamp"])
}
