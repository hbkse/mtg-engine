use crate::helpers::*;
use crate::ids::TRENO_DARK_CITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue};

// Treno, Dark City: This land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    town(TRENO_DARK_CITY, "Treno, Dark City", [Blue, Black])
}
