use crate::helpers::*;
use crate::ids::MAESTROS_THEATER;
use mtg_engine_core::card::CardDefinition;

// Maestros Theater: When this land enters, sacrifice it. When you do, search your library for a basic Island, Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle and you gain 1 life.
pub fn card() -> CardDefinition {
    sac_fetch_land(
        MAESTROS_THEATER,
        "Maestros Theater",
        ["Island", "Swamp", "Mountain"],
    )
}
