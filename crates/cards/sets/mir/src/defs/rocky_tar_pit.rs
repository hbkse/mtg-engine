use crate::helpers::*;
use crate::ids::ROCKY_TAR_PIT;
use mtg_engine_core::card::CardDefinition;

// Rocky Tar Pit: This land enters tapped.
// {T}, Sacrifice this land: Search your library for a Swamp or Mountain card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    tapped_fetch_land(ROCKY_TAR_PIT, "Rocky Tar Pit", ["Swamp", "Mountain"])
}
