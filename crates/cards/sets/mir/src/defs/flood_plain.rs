use crate::helpers::*;
use crate::ids::FLOOD_PLAIN;
use mtg_engine_core::card::CardDefinition;

// Flood Plain: This land enters tapped.
// {T}, Sacrifice this land: Search your library for a Plains or Island card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    tapped_fetch_land(FLOOD_PLAIN, "Flood Plain", ["Plains", "Island"])
}
