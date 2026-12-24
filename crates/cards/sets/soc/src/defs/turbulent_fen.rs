use crate::helpers::*;
use crate::ids::TURBULENT_FEN;
use mtg_engine_core::card::CardDefinition;

// Turbulent Fen: ({T}: Add {B} or {G}.)
// This land enters tapped unless your opponents control eight or more lands.
pub fn card() -> CardDefinition {
    turbulent_land(TURBULENT_FEN, "Turbulent Fen", ["Swamp", "Forest"])
}
