use crate::helpers::*;
use crate::ids::BAJOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Red, White};

// Bajor: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    trk_planet(BAJOR, "Bajor", [Red, White])
}
