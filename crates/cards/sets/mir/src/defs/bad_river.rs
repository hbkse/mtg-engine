use crate::helpers::*;
use crate::ids::BAD_RIVER;
use mtg_engine_core::card::CardDefinition;

// Bad River: This land enters tapped.
// {T}, Sacrifice this land: Search your library for an Island or Swamp card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    tapped_fetch_land(BAD_RIVER, "Bad River", ["Island", "Swamp"])
}
