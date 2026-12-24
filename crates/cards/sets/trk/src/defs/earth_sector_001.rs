use crate::helpers::*;
use crate::ids::EARTH_SECTOR_001;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Earth, Sector 001: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    trk_planet(EARTH_SECTOR_001, "Earth, Sector 001", [Green, Blue])
}
