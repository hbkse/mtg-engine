use crate::helpers::*;
use crate::ids::GRASSLANDS;
use mtg_engine_core::card::CardDefinition;

// Grasslands: This land enters tapped.
// {T}, Sacrifice this land: Search your library for a Forest or Plains card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    tapped_fetch_land(GRASSLANDS, "Grasslands", ["Forest", "Plains"])
}
