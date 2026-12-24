use crate::helpers::*;
use crate::ids::ROMULUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue};

// Romulus: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    trk_planet(ROMULUS, "Romulus", [Blue, Black])
}
