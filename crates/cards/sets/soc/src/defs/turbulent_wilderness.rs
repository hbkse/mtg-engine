use crate::helpers::*;
use crate::ids::TURBULENT_WILDERNESS;
use mtg_engine_core::card::CardDefinition;

// Turbulent Wilderness: ({T}: Add {G} or {U}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(
        TURBULENT_WILDERNESS,
        "Turbulent Wilderness",
        ["Forest", "Island"],
    )
}
