use crate::helpers::*;
use crate::ids::MOUNTAIN_VALLEY;
use mtg_engine_core::card::CardDefinition;

// Mountain Valley: This land enters tapped.
// {T}, Sacrifice this land: Search your library for a Mountain or Forest card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    tapped_fetch_land(MOUNTAIN_VALLEY, "Mountain Valley", ["Mountain", "Forest"])
}
