use crate::helpers::*;
use crate::ids::MURKY_SEWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue};

// Murky Sewer: This land enters tapped unless a player has 13 or less life.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    thirteen_life_land(MURKY_SEWER, "Murky Sewer", [Blue, Black])
}
