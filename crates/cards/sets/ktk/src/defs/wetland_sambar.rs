use crate::ids::WETLAND_SAMBAR;

use mtg_engine_core::card::*;

// Wetland Sambar:
pub fn card() -> CardDefinition {
    CardDefinition::creature(WETLAND_SAMBAR, "Wetland Sambar", "{1}{U}", &["Elk"], 2, 1)
}
