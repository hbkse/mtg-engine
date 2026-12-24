use crate::helpers::*;
use crate::ids::TURBULENT_STEPPE;
use mtg_engine_core::card::CardDefinition;

// Turbulent Steppe: ({T}: Add {R} or {W}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(TURBULENT_STEPPE, "Turbulent Steppe", ["Mountain", "Plains"])
}
